//! Narrow, supervised Windows workflows. The renderer never submits raw input.
use magichands_core::windows_task::Task;
#[cfg(windows)]
mod capture;
#[cfg(windows)]
mod desktop;
#[cfg(windows)]
mod eyes;
#[cfg(windows)]
mod input;
#[cfg(windows)]
mod overlay;
#[cfg(windows)]
pub mod speech;
#[cfg(windows)]
pub mod supervised;
#[cfg(windows)]
pub use desktop::{run, stop};
pub type Result<T> = std::result::Result<T, &'static str>;

pub fn allowed(task: &Task, exclusions: &str) -> bool {
    let app = match task {
        Task::Note(_) => "notepad.exe",
        Task::Rename(_) => "explorer.exe",
        Task::Search(_) => "msedge.exe",
        Task::Appearance(_) => "systemsettings.exe",
    };
    !exclusions.split([',', '\n']).map(str::trim).any(|s| {
        (matches!(task, Task::Appearance(_)) && s.eq_ignore_ascii_case("Settings"))
            || s.eq_ignore_ascii_case(app)
            || s.eq_ignore_ascii_case(task.app())
            || s.eq_ignore_ascii_case(app.trim_end_matches(".exe"))
    })
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct View {
    handle: usize,
    pid: u32,
    dpi: u32,
    bounds: [i32; 4],
    display: usize,
}

fn guard(
    expected: View,
    current: Option<View>,
    password: Option<bool>,
    stopped: bool,
) -> Result<()> {
    if stopped {
        return Err("Stopped. Review the current state before starting a new run.");
    }
    if password != Some(false) {
        return Err("Protected or unknown focus. Take over manually.");
    }
    if current != Some(expected)
        || expected.dpi == 0
        || expected.handle == 0
        || expected.pid == 0
        || expected.display == 0
    {
        return Err("The target, display or focus changed. No further input sent.");
    }
    Ok(())
}

// Compare 32 px tiles without retaining raw screen contents between frames.
fn tiles(bytes: &[u8], width: usize, height: usize) -> Vec<u64> {
    let cols = width.div_ceil(32);
    let mut hashes = vec![0xcbf29ce484222325u64; cols * height.div_ceil(32)];
    for (y, row) in bytes.chunks_exact(width * 4).take(height).enumerate() {
        for (x, tile) in row.chunks(32 * 4).enumerate() {
            let h = &mut hashes[(y / 32) * cols + x];
            for pixel in tile.as_chunks::<4>().0 {
                *h = (*h ^ u32::from_le_bytes(*pixel) as u64).wrapping_mul(1099511628211);
            }
        }
    }
    hashes
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn denylist_is_additive() {
        let t = Task::parse("note Hello").unwrap();
        assert!(!allowed(&t, "EXPLORER, Notepad.exe"));
        assert!(allowed(&t, "msedge.exe"));
        assert!(!allowed(&Task::Appearance(false), "Settings"));
        assert!(!allowed(&Task::Rename("Sample".into()), "Explorer"));
        assert!(!allowed(
            &Task::parse("search plants").unwrap(),
            "Microsoft Edge"
        ));
    }
    #[test]
    fn protected_unknown_stale_and_cancelled_never_dispatch() {
        let v = View {
            handle: 1,
            pid: 2,
            dpi: 96,
            bounds: [0, 0, 900, 500],
            display: 3,
        };
        let mut calls = 0;
        for (view, protected, cancelled) in [
            (Some(v), Some(true), false),
            (Some(v), None, false),
            (None, Some(false), false),
            (Some(v), Some(false), true),
            (Some(View { dpi: 120, ..v }), Some(false), false),
            (Some(View { handle: 5, ..v }), Some(false), false),
            (Some(View { pid: 6, ..v }), Some(false), false),
            (
                Some(View {
                    bounds: [1, 2, 3, 4],
                    ..v
                }),
                Some(false),
                false,
            ),
            (Some(View { display: 8, ..v }), Some(false), false),
        ] {
            if guard(v, view, protected, cancelled).is_ok() {
                calls += 1;
            }
        }
        assert_eq!(calls, 0);
        assert!(guard(v, Some(v), Some(false), false).is_ok());
    }
    #[test]
    fn diff_handles_partial_tiles() {
        let mut data = vec![0; 33 * 34 * 4];
        let a = tiles(&data, 33, 34);
        data[33 * 34 * 4 - 1] = 1;
        let b = tiles(&data, 33, 34);
        assert_eq!(a.len(), 4);
        assert_eq!(a[..3], b[..3]);
        assert_ne!(a[3], b[3]);
    }
}

#[cfg(all(test, windows))]
mod probes;
