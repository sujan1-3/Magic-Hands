//! Opt-in foreground checks on a disposable window. Never type into a password box.
use super::{
    eyes::{self, Eyes},
    overlay,
};
use std::{
    ptr::null_mut,
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize};
use windows_sys::{
    Win32::UI::{Input::KeyboardAndMouse::SetFocus, WindowsAndMessaging::*},
    core::w,
};

#[test]
#[ignore = "requires an interactive Windows desktop"]
fn password_focus() {
    assert_eq!(std::env::var("MAGICHANDS_INTERACTIVE").as_deref(), Ok("1"));
    // SAFETY: the test owns an empty native password edit control for its entire lifetime.
    unsafe {
        let frame = CreateWindowExW(
            0,
            w!("STATIC"),
            w!("MagicHands · disposable focus check"),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            120,
            100,
            490,
            160,
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
        );
        assert!(!frame.is_null());
        let field = CreateWindowExW(
            0,
            w!("EDIT"),
            w!(""),
            WS_CHILD | WS_VISIBLE | WS_BORDER | ES_PASSWORD as u32,
            30,
            40,
            330,
            34,
            frame,
            null_mut(),
            null_mut(),
            null_mut(),
        );
        assert!(!field.is_null());
        SetForegroundWindow(frame);
        SetFocus(field);
        let handle = frame as usize;
        let worker = thread::spawn(move || {
            thread::sleep(Duration::from_millis(450));
            RoInitialize(RO_INIT_MULTITHREADED).unwrap();
            let e = Eyes::new().unwrap();
            let deadline = Instant::now() + Duration::from_secs(110);
            while Instant::now() < deadline
                && (eyes::foreground() != handle || !e.is_password_probe())
            {
                thread::sleep(Duration::from_millis(100));
            }
            let active = eyes::foreground() == handle;
            let protected = e.is_password_probe();
            let blocked = matches!(e.focus(), Err(eyes::PRIVATE));
            drop(e);
            RoUninitialize();
            (active, protected, blocked)
        });
        while !worker.is_finished() {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            thread::sleep(Duration::from_millis(4));
        }
        DestroyWindow(frame);
        let checks = worker.join().unwrap();
        assert_eq!(checks, (true, true, true));
        println!("Real ES_PASSWORD focused, UIA IsPassword true, native focus guard rejected.");
    }
}

#[test]
#[ignore = "timing sample for a developer PC"]
fn stop_under_load() {
    let end = AtomicBool::new(false);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                while !end.load(Ordering::Relaxed) {
                    std::hint::black_box(super::tiles(&[8; 32 * 32 * 4], 32, 32));
                }
            });
        }
        let max = overlay::measure();
        end.store(true, Ordering::Relaxed);
        println!("100 interruptions under 4 concurrent tile workers, max gate latency {max:?}.");
        assert!(max < Duration::from_millis(100));
    });
}
