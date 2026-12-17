use super::{Result, View, guard, overlay};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
use windows::Win32::{
    Foundation::HWND,
    System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance},
    UI::Accessibility::*,
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, RECT},
    Graphics::Gdi::{MONITOR_DEFAULTTONULL, MonitorFromWindow},
    System::Threading::*,
    UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::*},
};

pub type Element = IUIAutomationElement;
pub const MISSING: &str = "The expected app or field was not ready. Check the foreground window.";
pub const PRIVATE: &str = "Protected or unverified focus. Take over manually.";
pub fn foreground() -> usize {
    unsafe { GetForegroundWindow() as usize }
}
pub fn view() -> Option<View> {
    // SAFETY: Win32 populates the stack values. A disappearing HWND invalidates the snapshot.
    unsafe {
        let h = GetForegroundWindow();
        if h.is_null() || IsWindowVisible(h) == 0 || IsIconic(h) != 0 {
            return None;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        let mut r = RECT::default();
        if GetWindowRect(h, &mut r) == 0 || r.right <= r.left || r.bottom <= r.top {
            return None;
        }
        Some(View {
            handle: h as usize,
            pid,
            dpi: GetDpiForWindow(h),
            bounds: [r.left, r.top, r.right, r.bottom],
            display: MonitorFromWindow(h, MONITOR_DEFAULTTONULL) as usize,
        })
    }
}
pub(crate) fn image(pid: u32) -> Option<PathBuf> {
    // SAFETY: only the foreground process image name is queried, with limited access.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut name = [0u16; 1024];
        let mut n = name.len() as u32;
        let valid = QueryFullProcessImageNameW(h, 0, name.as_mut_ptr(), &mut n);
        CloseHandle(h);
        if valid == 0 {
            return None;
        }
        Some(PathBuf::from(
            String::from_utf16_lossy(&name[..n as usize]).to_ascii_lowercase(),
        ))
    }
}
pub(crate) fn title(h: usize) -> String {
    let mut buf = [0; 512];
    let len = unsafe { GetWindowTextW(h as _, buf.as_mut_ptr(), buf.len() as i32) };
    String::from_utf16_lossy(&buf[..len as usize])
}
pub fn matches_title(v: View, expected: &str) -> bool {
    title(v.handle)
        .to_lowercase()
        .contains(&expected.to_lowercase())
}
// Settings can be a child of ApplicationFrameHost. Accept only the real
// SystemSettings process, and only inside the foreground Settings frame.
fn system_image(pid: u32, suffix: &str) -> bool {
    let Some(root) = std::env::var_os("SystemRoot") else {
        return false;
    };
    image(pid).is_some_and(|path| {
        path == PathBuf::from(root.to_string_lossy().to_lowercase()).join(suffix)
    })
}
fn settings_process(pid: u32) -> bool {
    system_image(pid, r"immersivecontrolpanel\systemsettings.exe")
}
fn settings_host(pid: u32) -> bool {
    system_image(pid, r"system32\applicationframehost.exe")
}
fn target(v: View, app: &str) -> bool {
    let Some(path) = image(v.pid) else {
        return false;
    };
    let program_files = ["ProgramFiles", "ProgramFiles(x86)"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(|p| PathBuf::from(p.to_string_lossy().to_lowercase()));
    match app {
        "Notepad" => {
            system_image(v.pid, r"system32\notepad.exe")
                || system_image(v.pid, "notepad.exe")
                || program_files.into_iter().any(|p| {
                    path.strip_prefix(p.join("windowsapps"))
                        .is_ok_and(|package| {
                            let name = package.to_string_lossy();
                            name.starts_with("microsoft.windowsnotepad_")
                                && name.ends_with(r"\notepad.exe")
                        })
                })
        }
        "File Explorer" => system_image(v.pid, "explorer.exe"),
        "Microsoft Edge" => program_files
            .into_iter()
            .any(|p| path == p.join(r"microsoft\edge\application\msedge.exe")),
        "Windows Settings" => settings_process(v.pid) || settings_host(v.pid),
        _ => false,
    }
}
pub fn ready(app: &str, marker: &str) -> Result<View> {
    let until = Instant::now() + Duration::from_secs(12);
    while Instant::now() < until {
        overlay::delay(90)?;
        if let Some(v) = view()
            && target(v, app)
            && matches_title(v, marker)
        {
            overlay::delay(240)?;
            if view() == Some(v) {
                return Ok(v);
            }
        }
    }
    Err(MISSING)
}

pub fn name(e: &Element) -> String {
    unsafe { e.CurrentName() }
        .map(|v| v.to_string())
        .unwrap_or_default()
}
pub fn id(e: &Element) -> String {
    unsafe { e.CurrentAutomationId() }
        .map(|v| v.to_string())
        .unwrap_or_default()
}
pub fn role(e: &Element) -> UIA_CONTROLTYPE_ID {
    unsafe { e.CurrentControlType() }.unwrap_or_default()
}
pub fn safe(e: &Element) -> bool {
    unsafe {
        e.CurrentIsPassword().is_ok_and(|v| !v.as_bool())
            && e.CurrentIsEnabled().is_ok_and(|v| v.as_bool())
            && e.CurrentIsOffscreen().is_ok_and(|v| !v.as_bool())
    }
}
pub fn value(e: &Element) -> Result<String> {
    if !safe(e) {
        return Err(PRIVATE);
    }
    unsafe {
        e.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
            .and_then(|p| p.CurrentValue())
    }
    .map(|s| s.to_string())
    .map_err(|_| MISSING)
}
pub fn cue(e: &Element, v: View) -> Result<()> {
    let r = unsafe { e.CurrentBoundingRectangle() }.map_err(|_| MISSING)?;
    let [left, top, right, bottom] = v.bounds;
    if r.right <= r.left
        || r.bottom <= r.top
        || r.left < left - 2
        || r.right > right + 2
        || r.top < top - 2
        || r.bottom > bottom + 2
    {
        return Err(MISSING);
    }
    overlay::cue(
        r.left + ((r.right - r.left) / 2).min(85),
        r.top + ((r.bottom - r.top) / 2).min(36),
    )
}
pub struct Eyes(pub(crate) IUIAutomation, pub(crate) bool);
impl Eyes {
    #[cfg(test)]
    pub fn is_password_probe(&self) -> bool {
        unsafe {
            self.0
                .GetFocusedElement()
                .and_then(|e| e.CurrentIsPassword())
        }
        .is_ok_and(|p| p.as_bool())
    }

    pub fn new() -> Result<Self> {
        // SAFETY: COM is initialized for the worker and interfaces stay on that worker.
        unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) }
            .map(|api| Self(api, false))
            .map_err(|_| "Windows UI Automation is unavailable.")
    }
    pub fn focus(&self) -> Result<Element> {
        let e = unsafe { self.0.GetFocusedElement() }.map_err(|_| PRIVATE)?;
        if !safe(&e) {
            return Err(PRIVATE);
        }
        let label = format!("{} {}", name(&e), id(&e)).to_lowercase();
        if [
            "password",
            "passcode",
            "payment",
            "one-time",
            "card number",
            "security code",
            "authenticator",
            "pin code",
            "secret",
        ]
        .iter()
        .any(|s| label.contains(s))
        {
            return Err(PRIVATE);
        }
        Ok(e)
    }
    pub(crate) fn belongs(&self, v: View, e: &Element) -> bool {
        // SAFETY: the worker owns these interfaces. Require a bounded ancestry
        // walk to the exact HWND for general control, even for same-process tabs.
        unsafe {
            let Ok(pid) = e.CurrentProcessId() else {
                return false;
            };
            if !self.1 && pid as u32 == v.pid {
                return true;
            }
            if !self.1 && (!settings_host(v.pid) || !settings_process(pid as u32)) {
                return false;
            }
            let Ok(walker) = self.0.RawViewWalker() else {
                return false;
            };
            let mut node = e.clone();
            for _ in 0..48 {
                if node
                    .CurrentNativeWindowHandle()
                    .is_ok_and(|h| h.0 as usize == v.handle)
                {
                    return true;
                }
                let Ok(parent) = walker.GetParentElement(&node) else {
                    return false;
                };
                node = parent;
            }
        }
        false
    }
    pub fn check(&self, v: View) -> Result<Element> {
        overlay::check()?;
        let el = self.focus()?;
        if !self.belongs(v, &el) {
            return Err("The focused control belongs to another process.");
        }
        guard(
            v,
            view(),
            unsafe { el.CurrentIsPassword() }.ok().map(|b| b.as_bool()),
            overlay::check().is_err(),
        )?;
        Ok(el)
    }
    pub fn wait(&self, v: View, predicate: impl Fn(&Element) -> bool) -> Result<Element> {
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            overlay::delay(75)?;
            let e = self.check(v)?;
            if predicate(&e) {
                return Ok(e);
            }
            if Instant::now() > until {
                return Err(MISSING);
            }
        }
    }
    // Restrict the visible tree to one approved window and role. No document text, logs or values.
    pub fn nodes(&self, v: View, kind: UIA_CONTROLTYPE_ID) -> Result<Vec<Element>> {
        self.check(v)?;
        unsafe {
            let root = self
                .0
                .ElementFromHandle(HWND(v.handle as _))
                .map_err(|_| MISSING)?;
            let filter = self
                .0
                .CreatePropertyCondition(UIA_ControlTypePropertyId, &kind.0.into())
                .map_err(|_| MISSING)?;
            let items = root
                .FindAll(TreeScope_Descendants, &filter)
                .map_err(|_| MISSING)?;
            let mut result = Vec::new();
            for index in 0..items.Length().map_err(|_| MISSING)?.min(128) {
                overlay::check()?;
                let e = items.GetElement(index).map_err(|_| MISSING)?;
                if self.belongs(v, &e) && safe(&e) {
                    result.push(e)
                }
            }
            Ok(result)
        }
    }
    pub fn capture_allowed(&self, v: View) -> Result<()> {
        self.check(v)?;
        unsafe {
            let root = self
                .0
                .ElementFromHandle(HWND(v.handle as _))
                .map_err(|_| MISSING)?;
            let protected = self
                .0
                .CreatePropertyCondition(UIA_IsPasswordPropertyId, &true.into())
                .map_err(|_| PRIVATE)?;
            let fields = root
                .FindAll(TreeScope_Descendants, &protected)
                .map_err(|_| PRIVATE)?;
            if fields.Length().map_err(|_| PRIVATE)? != 0 {
                return Err(PRIVATE);
            }
        }
        Ok(())
    }
}
