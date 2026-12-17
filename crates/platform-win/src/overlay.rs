//! A separate message thread owns the hooks, stop window and annotation layer.
//! Callbacks set one bit and forward the event. Never retain typed keys or mouse data.
use crate::Result;
use std::{
    ptr::null_mut,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{LibraryLoader::GetModuleHandleW, SystemInformation::GetTickCount64},
        UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
    core::w,
};

pub const TAG: usize = 0x4d484e44;
static CANCEL: AtomicBool = AtomicBool::new(true);
static HEARTBEAT: AtomicU64 = AtomicU64::new(0);
static ESC: AtomicU64 = AtomicU64::new(0);
static POINTER: Mutex<Option<(i32, i32, Instant)>> = Mutex::new(None);
static CAPTION: Mutex<String> = Mutex::new(String::new());
pub fn caption(value: &str) -> Result<()> {
    *CAPTION.lock().map_err(|_| "Overlay unavailable.")? = value.chars().take(140).collect();
    check()
}
const TRAY: u32 = WM_APP + 12;
pub fn cancel() {
    CANCEL.store(true, Ordering::SeqCst)
}
pub fn check() -> Result<()> {
    if CANCEL.load(Ordering::SeqCst)
        || unsafe { GetTickCount64() }.saturating_sub(HEARTBEAT.load(Ordering::Acquire)) > 95
    {
        cancel();
        Err("Stopped by input or a lost safety signal. Check the app before starting again.")
    } else {
        Ok(())
    }
}
pub fn delay(ms: u64) -> Result<()> {
    let until = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < until {
        check()?;
        thread::sleep(Duration::from_millis(5));
    }
    check()
}
pub fn cue(x: i32, y: i32) -> Result<()> {
    *POINTER.lock().map_err(|_| "Overlay unavailable.")? = Some((x, y, Instant::now()));
    delay(340)
}
unsafe extern "system" fn keyboard(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: Windows supplies KBDLLHOOKSTRUCT only for nonnegative hook codes.
    unsafe {
        if code >= 0 {
            let event = &*(l as *const KBDLLHOOKSTRUCT);
            if event.dwExtraInfo != TAG || event.flags & LLKHF_INJECTED == 0 {
                if event.vkCode == VK_ESCAPE as u32 {
                    let now = GetTickCount64();
                    if now.saturating_sub(ESC.swap(now, Ordering::SeqCst)) <= 1000 {
                        cancel();
                    }
                }
                // The first physical key, including Escape, already preempts input.
                cancel();
            }
        }
        CallNextHookEx(null_mut(), code, w, l)
    }
}
unsafe extern "system" fn mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code >= 0 {
        // Only the paired mouse batch submitted by this worker is exempt.
        let event = unsafe { &*(l as *const MSLLHOOKSTRUCT) };
        if event.dwExtraInfo != TAG || event.flags & LLMHF_INJECTED == 0 {
            cancel();
        }
    }
    unsafe { CallNextHookEx(null_mut(), code, w, l) }
}
unsafe extern "system" fn stop_proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: h is the stop window of this message thread. All GDI resources are scoped.
    unsafe {
        match msg {
            WM_HOTKEY | WM_LBUTTONDOWN | WM_CLOSE | WM_DISPLAYCHANGE | WM_DPICHANGED => {
                cancel();
                0
            }
            TRAY if matches!(l as u32, WM_LBUTTONDOWN | WM_RBUTTONDOWN) => {
                cancel();
                0
            }
            WM_PAINT => {
                let mut p = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut p);
                let b = CreateSolidBrush(0x00342BBC);
                FillRect(
                    dc,
                    &RECT {
                        left: 0,
                        top: 0,
                        right: 320,
                        bottom: 52,
                    },
                    b,
                );
                DeleteObject(b);
                SetBkMode(dc, TRANSPARENT as i32);
                SetTextColor(dc, 0x00FFFFFF);
                let text: Vec<u16> = "MagicHands    |    STOP    Esc Esc"
                    .encode_utf16()
                    .collect();
                TextOutW(dc, 14, 16, text.as_ptr(), text.len() as i32);
                EndPaint(h, &p);
                0
            }
            _ => DefWindowProcW(h, msg, w, l),
        }
    }
}
fn paint(h: HWND, rect: RECT, origin: (i32, i32)) -> bool {
    // SAFETY: the thread owns this layered window. Restore selected objects before deletion.
    unsafe {
        let dc = GetDC(h);
        if dc.is_null() {
            return false;
        }
        let key = CreateSolidBrush(0x00ff00ff);
        FillRect(dc, &rect, key);
        DeleteObject(key);
        let pen = CreatePen(PS_SOLID, 5, 0x00ef8866);
        let old = SelectObject(dc, pen);
        let brush = SelectObject(dc, GetStockObject(HOLLOW_BRUSH));
        let painted = Rectangle(dc, 2, 2, rect.right - 2, rect.bottom - 2) != 0;
        if let Some((x, y, start)) = POINTER.lock().ok().and_then(|p| *p) {
            let (x, y) = (x - origin.0, y - origin.1);
            let r = 14 + ((start.elapsed().as_millis() / 12) % 22) as i32;
            Ellipse(dc, x - r, y - r, x + r, y + r);
            MoveToEx(dc, x + 60, y - 60, null_mut());
            LineTo(dc, x + 19, y - 19);
            LineTo(dc, x + 21, y - 42);
            MoveToEx(dc, x + 19, y - 19, null_mut());
            LineTo(dc, x + 42, y - 21);
            DrawIconEx(
                dc,
                x - 7,
                y - 4,
                LoadCursorW(null_mut(), IDC_HAND),
                34,
                34,
                0,
                null_mut(),
                DI_NORMAL,
            );
        }
        if let Ok(text) = CAPTION.lock()
            && !text.is_empty()
        {
            let mut msg: Vec<u16> = text.encode_utf16().collect();
            let left = GetSystemMetrics(SM_CXSCREEN) / 2 - origin.0;
            let bottom = GetSystemMetrics(SM_CYSCREEN) - origin.1 - 80;
            let mut panel = RECT {
                left: left - 280,
                top: bottom - 88,
                right: left + 280,
                bottom,
            };
            let bg = CreateSolidBrush(0x0033241c);
            FillRect(dc, &panel, bg);
            DeleteObject(bg);
            SetTextColor(dc, 0x00ffffff);
            SetBkMode(dc, TRANSPARENT as i32);
            panel.top += 12;
            panel.left += 12;
            panel.right -= 12;
            DrawTextW(
                dc,
                msg.as_mut_ptr(),
                msg.len() as i32,
                &mut panel,
                DT_CENTER | DT_WORDBREAK | DT_NOPREFIX,
            );
        }
        SelectObject(dc, brush);
        SelectObject(dc, old);
        DeleteObject(pen);
        ReleaseDC(h, dc);
        painted
    }
}

pub struct Watch(Option<thread::JoinHandle<()>>);
impl Drop for Watch {
    fn drop(&mut self) {
        cancel();
        if let Some(t) = self.0.take() {
            let _ = t.join();
        }
    }
}
impl Watch {
    pub fn start(owner: usize) -> Result<Self> {
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        *POINTER.lock().map_err(|_| "Overlay unavailable.")? = None;
        CAPTION.lock().map_err(|_| "Overlay unavailable.")?.clear();
        ESC.store(0, Ordering::Relaxed);
        CANCEL.store(false, Ordering::SeqCst);
        let handle = thread::spawn(move || {
            // SAFETY: no window handle or callback data escapes this thread. Hooks are removed
            // and both windows destroyed here, including on a partial setup failure.
            unsafe {
                let module = GetModuleHandleW(std::ptr::null());
                let name = w!("MagicHandsM3Stop");
                let class = WNDCLASSW {
                    lpfnWndProc: Some(stop_proc),
                    lpszClassName: name,
                    hInstance: module,
                    hCursor: LoadCursorW(null_mut(), IDC_HAND),
                    ..Default::default()
                };
                RegisterClassW(&class);
                let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
                let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
                let width = GetSystemMetrics(SM_CXVIRTUALSCREEN);
                let height = GetSystemMetrics(SM_CYVIRTUALSCREEN);
                let ex = WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
                let layer = CreateWindowExW(
                    ex | WS_EX_LAYERED | WS_EX_TRANSPARENT,
                    w!("STATIC"),
                    w!(""),
                    WS_POPUP,
                    x,
                    y,
                    width,
                    height,
                    null_mut(),
                    null_mut(),
                    module,
                    null_mut(),
                );
                let btn = CreateWindowExW(
                    ex,
                    name,
                    w!("MagicHands Stop"),
                    WS_POPUP,
                    GetSystemMetrics(SM_CXSCREEN) - 306,
                    16,
                    284,
                    48,
                    null_mut(),
                    null_mut(),
                    module,
                    null_mut(),
                );
                let color = SetLayeredWindowAttributes(layer, 0x00ff00ff, 255, LWA_COLORKEY);
                ShowWindow(layer, SW_SHOWNOACTIVATE);
                ShowWindow(btn, SW_SHOWNOACTIVATE);
                UpdateWindow(layer);
                UpdateWindow(btn);
                let mut icon = NOTIFYICONDATAW {
                    cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                    hWnd: btn,
                    uID: 1,
                    uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
                    uCallbackMessage: TRAY,
                    hIcon: LoadIconW(null_mut(), IDI_INFORMATION),
                    ..Default::default()
                };
                for (a, b) in icon.szTip.iter_mut().zip("Stop MagicHands".encode_utf16()) {
                    *a = b
                }
                let tray = Shell_NotifyIconW(NIM_ADD, &icon);
                let hot = RegisterHotKey(
                    btn,
                    1,
                    MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
                    VK_SPACE as u32,
                );
                let hot_error = if hot == 0 { GetLastError() } else { 0 };
                let keys = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), module, 0);
                let pointer = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), module, 0);
                let bounds = RECT {
                    left: 0,
                    top: 0,
                    right: width,
                    bottom: height,
                };
                let ok = !layer.is_null()
                    && !btn.is_null()
                    && color != 0
                    && tray != 0
                    && hot != 0
                    && !keys.is_null()
                    && !pointer.is_null()
                    && paint(layer, bounds, (x, y));
                HEARTBEAT.store(GetTickCount64(), Ordering::Release);
                let _ = tx.send(if ok {
                    Ok(())
                } else if hot == 0 && hot_error == ERROR_HOTKEY_ALREADY_REGISTERED {
                    Err("Ctrl+Shift+Space is in use. Release that shortcut and try again.")
                } else if hot == 0 {
                    Err("Windows denied the emergency shortcut. Use an ordinary interactive desktop. No action taken.")
                } else {
                    Err("The stop controls or input monitor could not be started.")
                });
                let mut last = Instant::now();
                while ok && !CANCEL.load(Ordering::SeqCst) {
                    HEARTBEAT.store(GetTickCount64(), Ordering::Release);
                    let mut m = MSG::default();
                    while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 {
                        TranslateMessage(&m);
                        DispatchMessageW(&m);
                    }
                    if IsWindowVisible(btn) == 0
                        || IsWindowVisible(layer) == 0
                        || IsWindow(owner as HWND) == 0
                    {
                        cancel()
                    }
                    if last.elapsed() >= Duration::from_millis(48) {
                        if !paint(layer, bounds, (x, y)) {
                            cancel()
                        }
                        last = Instant::now();
                    }
                    thread::sleep(Duration::from_millis(4));
                }
                cancel();
                if !keys.is_null() {
                    UnhookWindowsHookEx(keys);
                }
                if !pointer.is_null() {
                    UnhookWindowsHookEx(pointer);
                }
                UnregisterHotKey(btn, 1);
                if tray != 0 {
                    Shell_NotifyIconW(NIM_DELETE, &icon);
                }
                DestroyWindow(btn);
                DestroyWindow(layer);
                UnregisterClassW(name, module);
            }
        });
        let watch = Self(Some(handle));
        rx.recv_timeout(Duration::from_secs(4))
            .map_err(|_| "Stop controls timed out.")??;
        check()?;
        Ok(watch)
    }
}

#[cfg(test)]
pub fn measure() -> Duration {
    let mut max = Duration::ZERO;
    for _ in 0..100 {
        HEARTBEAT.store(unsafe { GetTickCount64() }, Ordering::Release);
        CANCEL.store(false, Ordering::Release);
        let t = thread::spawn(|| {
            thread::sleep(Duration::from_millis(1));
            let start = Instant::now();
            cancel();
            start
        });
        let _ = delay(100);
        let observed = Instant::now();
        let start = t.join().unwrap();
        max = max.max(observed.saturating_duration_since(start));
    }
    max
}
