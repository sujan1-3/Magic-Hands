//! Secrets are processed by Rust and the host keystore only.
use magichands_providers::Result;
use std::fs::{self, File};
use tauri::{AppHandle, Manager};
const LOCKED: &str = "The OS credential store is unavailable or busy.";
pub fn lock(app: &AppHandle) -> Result<File> {
    let path = app.path().app_local_data_dir().map_err(|_| LOCKED)?;
    fs::create_dir_all(&path).map_err(|_| LOCKED)?;
    let lock = File::options()
        .create(true)
        .write(true)
        .truncate(false)
        .open(path.join("provider.lock"))
        .map_err(|_| LOCKED)?;
    lock.try_lock().map_err(|_| LOCKED)?;
    Ok(lock)
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::{
        Foundation::LocalFree,
        Security::Cryptography::{
            CRYPT_INTEGER_BLOB as Blob, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData,
            CryptUnprotectData,
        },
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
    };
    fn crypt(input: &[u8], seal: bool) -> Result<Vec<u8>> {
        if input.is_empty() || input.len() > 1024 * 1024 {
            return Err(LOCKED);
        }
        let src = Blob {
            cbData: input.len() as u32,
            pbData: input.as_ptr().cast_mut(),
        };
        let mut dst = Blob {
            cbData: 0,
            pbData: null_mut(),
        };
        // SAFETY: src lives for the synchronous call. DPAPI allocates dst with LocalAlloc.
        // Use the current user's context and no interactive fallback or machine-wide key.
        unsafe {
            let ok = if seal {
                CryptProtectData(
                    &src,
                    null(),
                    null(),
                    null(),
                    null(),
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut dst,
                )
            } else {
                CryptUnprotectData(
                    &src,
                    null_mut(),
                    null(),
                    null(),
                    null(),
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut dst,
                )
            };
            if ok == 0 || dst.pbData.is_null() {
                return Err(LOCKED);
            }
            let bytes = std::slice::from_raw_parts_mut(dst.pbData, dst.cbData as usize);
            let result = bytes.to_vec();
            bytes.fill(0);
            LocalFree(dst.pbData.cast());
            Ok(result)
        }
    }
    pub fn read(app: &AppHandle, slot: &str) -> Result<String> {
        let path = app
            .path()
            .app_local_data_dir()
            .map_err(|_| LOCKED)?
            .join(slot);
        match fs::read(path) {
            Ok(buf) => String::from_utf8(crypt(&buf, false)?).map_err(|_| LOCKED),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
            _ => Err(LOCKED),
        }
    }
    pub fn write(app: &AppHandle, slot: &str, data: &str) -> Result<()> {
        let path = app
            .path()
            .app_local_data_dir()
            .map_err(|_| LOCKED)?
            .join(slot);
        if data.is_empty() {
            return match fs::remove_file(path) {
                Ok(_) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                _ => Err(LOCKED),
            };
        }
        let tmp = path.with_extension("new");
        fs::write(&tmp, crypt(data.as_bytes(), true)?)
            .and_then(|_| fs::rename(tmp, path))
            .map_err(|_| LOCKED)
    }
    pub fn browser(_app: &AppHandle, url: &str) -> Result<()> {
        if !url.starts_with("https://auth.openai.com/api/accounts/authorize?") {
            return Err(LOCKED);
        }
        let path: Vec<u16> = url.encode_utf16().chain([0]).collect();
        // SAFETY: one NUL-terminated, fixed-origin HTTPS URL, passed as a document without shell arguments.
        let res = unsafe {
            ShellExecuteW(
                null_mut(),
                null(),
                path.as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL,
            )
        };
        if (res as isize) <= 32 {
            Err("Could not open the system browser.")
        } else {
            Ok(())
        }
    }
    #[test]
    fn windows_user_roundtrip() {
        let msg = b"synthetic non-secret";
        let encrypted = crypt(msg, true).unwrap();
        assert_ne!(&encrypted, msg);
        assert_eq!(crypt(&encrypted, false).unwrap(), msg);
    }
}
#[cfg(target_os = "android")]
mod platform {
    use super::*;
    use serde_json::{Value, json};
    use tauri::plugin::PluginHandle;
    pub struct Store(pub PluginHandle<tauri::Wry>);
    fn call(app: &AppHandle, method: &str, payload: Value) -> Result<Value> {
        app.state::<Store>()
            .0
            .run_mobile_plugin(method, payload)
            .map_err(|_| LOCKED)
    }
    pub fn read(app: &AppHandle, slot: &str) -> Result<String> {
        call(app, "loadSecret", json!({"slot":slot}))?["value"]
            .as_str()
            .map(str::to_string)
            .ok_or(LOCKED)
    }
    pub fn write(app: &AppHandle, slot: &str, data: &str) -> Result<()> {
        call(app, "saveSecret", json!({"slot":slot,"value":data})).map(|_| ())
    }
    pub fn browser(app: &AppHandle, url: &str) -> Result<()> {
        call(app, "authorize", json!({"url":url})).map(|_| ())
    }
}
#[cfg(not(any(windows, target_os = "android")))]
mod platform {
    use super::*;
    pub fn read(_: &AppHandle, _: &str) -> Result<String> {
        Err(LOCKED)
    }
    pub fn write(_: &AppHandle, _: &str, _: &str) -> Result<()> {
        Err(LOCKED)
    }
    pub fn browser(_: &AppHandle, _: &str) -> Result<()> {
        Err(LOCKED)
    }
}
pub use platform::*;
