//! Keyboard gestures for approved tasks. No global command or pointer IPC.
use crate::{
    Result, View,
    eyes::{Element, Eyes, matches_title},
    overlay,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
fn key(vk: u16, scan: u16, flags: u32) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: overlay::TAG,
            },
        },
    }
}
pub enum Gesture {
    Save,
    Rename,
    SelectAll,
    Address,
    Enter,
    Escape,
}
impl Gesture {
    pub(crate) fn batch(self) -> Vec<INPUT> {
        let (vk, ctrl) = match self {
            Self::Save => (b'S' as u16, true),
            Self::Rename => (VK_F2, false),
            Self::SelectAll => (b'A' as u16, true),
            Self::Address => (b'L' as u16, true),
            Self::Enter => (VK_RETURN, false),
            Self::Escape => (VK_ESCAPE, false),
        };
        let mut keys = Vec::new();
        if ctrl {
            keys.push(key(VK_CONTROL, 0, 0))
        }
        keys.extend([key(vk, 0, 0), key(vk, 0, KEYEVENTF_KEYUP)]);
        if ctrl {
            keys.push(key(VK_CONTROL, 0, KEYEVENTF_KEYUP))
        }
        keys
    }
}

/// Called only after native review, hit testing and a visible cue.
pub(crate) fn click(x: i32, y: i32) -> Result<()> {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let metric = |m| unsafe { GetSystemMetrics(m) };
    let scale = |n: i32, origin: i32, size: i32| -> Result<i32> {
        if size < 2 || n < origin || n >= origin + size {
            return Err("Target outside desktop.");
        }
        Ok(((n - origin) as i64 * 65535 / (size - 1) as i64) as i32)
    };
    let dx = scale(x, metric(SM_XVIRTUALSCREEN), metric(SM_CXVIRTUALSCREEN))?;
    let dy = scale(y, metric(SM_YVIRTUALSCREEN), metric(SM_CYVIRTUALSCREEN))?;
    let mouse = |flags| INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx,
                dy,
                dwFlags: flags,
                dwExtraInfo: overlay::TAG,
                ..Default::default()
            },
        },
    };
    let batch = [
        mouse(MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK),
        mouse(MOUSEEVENTF_LEFTDOWN),
        mouse(MOUSEEVENTF_LEFTUP),
    ];
    if [
        VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN, VK_LBUTTON, VK_RBUTTON,
    ]
    .iter()
    .any(|&v| unsafe { GetAsyncKeyState(v as i32) } < 0)
    {
        return Err("Release all keys and buttons.");
    }
    overlay::check()?;
    let n = unsafe { SendInput(3, batch.as_ptr(), size_of::<INPUT>() as i32) };
    if n != 3 {
        if n == 2 {
            unsafe {
                SendInput(1, &batch[2], size_of::<INPUT>() as i32);
            }
        }
        overlay::cancel();
        return Err("Click interrupted. Inspect the app.");
    }
    overlay::check()
}
pub(crate) fn dispatch(batch: &[INPUT]) -> Result<()> {
    overlay::check()?;
    if [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
        .iter()
        .any(|&vk| unsafe { GetAsyncKeyState(vk as i32) } < 0)
    {
        return Err("Release modifier keys and start again.");
    }
    // SAFETY: batch owns each INPUT and always pairs downs and ups in one SendInput call.
    let n = unsafe {
        SendInput(
            batch.len() as u32,
            batch.as_ptr(),
            size_of::<INPUT>() as i32,
        )
    } as usize;
    if n != batch.len() {
        for e in batch[..n].iter().rev() {
            let mut release = *e;
            unsafe {
                if e.Anonymous.ki.dwFlags & KEYEVENTF_KEYUP == 0 {
                    release.Anonymous.ki.dwFlags |= KEYEVENTF_KEYUP;
                    SendInput(1, &release, size_of::<INPUT>() as i32);
                }
            }
        }
        overlay::cancel();
        return Err("Windows declined part of the input. Check the result manually.");
    }
    overlay::check()
}

pub struct Target<'a> {
    pub eyes: &'a Eyes,
    pub v: View,
    pub marker: &'a str,
    pub field: fn(&Element) -> bool,
}
impl Target<'_> {
    pub fn checked(&self) -> Result<Element> {
        let e = self.eyes.check(self.v)?;
        if !matches_title(self.v, self.marker) || !(self.field)(&e) {
            return Err("Target changed. No further input sent.");
        }
        Ok(e)
    }
    pub fn press(&self, g: Gesture) -> Result<()> {
        self.checked()?;
        dispatch(&g.batch())?;
        overlay::delay(90)
    }
    pub fn type_text(&self, text: &str) -> Result<()> {
        for ch in text.chars() {
            let mut batch = Vec::with_capacity(4);
            for &unit in ch.encode_utf16(&mut [0; 2]).iter() {
                batch.push(key(0, unit, KEYEVENTF_UNICODE));
                batch.push(key(0, unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
            }
            self.checked()?;
            dispatch(&batch)?;
        }
        overlay::delay(140)
    }
}
