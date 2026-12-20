//! Native first-launch progress UI while a thin desktop installer downloads the latest release.
//!
//! Respects [`vellum_dialog::NO_DIALOG`] and `--offscreen`, running the download headlessly when
//! either is set so automated tests and `just smoke` never open a window.

use std::sync::atomic::AtomicBool;
#[cfg(any(target_os = "macos", windows))]
use std::sync::atomic::Ordering;
#[cfg(any(target_os = "macos", windows))]
use std::sync::{Arc, Mutex};

use crate::window::UserEvent;
#[cfg(any(test, target_os = "macos", windows))]
use vellum_update::BootstrapStage;
use vellum_update::fetch::Ureq;
use vellum_update::{BootstrapConfig, BootstrapError, bootstrap};
use winit::event_loop::EventLoop;

use vellum_dialog::NO_DIALOG;

/// Winit allows one event loop per process. A Linux bootstrap borrows the loop
/// before the game takes ownership of it. Headless startup never creates one.
#[derive(Default)]
pub struct Startup {
    events: Option<EventLoop<UserEvent>>,
}

impl Startup {
    pub fn into_events(self) -> Result<EventLoop<UserEvent>, String> {
        self.events.map_or_else(new_events, Ok)
    }
}

fn new_events() -> Result<EventLoop<UserEvent>, String> {
    EventLoop::with_user_event()
        .build()
        .map_err(|error| format!("no event loop: {error}"))
}

/// Runs [`bootstrap`] with a native progress window when interactive, or headlessly when
/// `VELLUM_NO_DIALOG` or `offscreen` is set.
pub fn run(
    startup: &mut Startup,
    config: &BootstrapConfig,
    commit_for_ua: &str,
    offscreen: bool,
) -> Result<String, BootstrapError> {
    if offscreen || std::env::var_os(NO_DIALOG).is_some() {
        #[cfg(feature = "test-hooks")]
        let http = Ureq::for_test_origin(commit_for_ua, &config.origin);
        #[cfg(not(feature = "test-hooks"))]
        let http = Ureq::new(commit_for_ua);
        let cancel = AtomicBool::new(false);
        return bootstrap(config, &http, &cancel, &mut |_| {});
    }
    #[cfg(target_os = "linux")]
    {
        run_interactive(startup, config, commit_for_ua)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = startup;
        run_interactive(config, commit_for_ua)
    }
}

/// Formats a user-facing status line and optional percentage (`0..=100`) for `stage`.
#[cfg(any(test, target_os = "macos", windows))]
pub(crate) fn format_stage(stage: &BootstrapStage) -> (String, Option<u8>) {
    match stage {
        BootstrapStage::Checking => ("Checking for updates...".to_owned(), None),
        BootstrapStage::Downloading {
            downloaded_bytes,
            total_bytes,
            ..
        } => {
            if let Some(ratio) = downloaded_bytes
                .saturating_mul(100)
                .checked_div(*total_bytes)
            {
                let pct = ratio.min(100) as u8;
                let done_mb = *downloaded_bytes as f64 / (1024.0 * 1024.0);
                let total_mb = *total_bytes as f64 / (1024.0 * 1024.0);
                (
                    format!("Downloading Vellum... {done_mb:.1} / {total_mb:.1} MB"),
                    Some(pct),
                )
            } else {
                ("Downloading Vellum...".to_owned(), None)
            }
        }
        BootstrapStage::Installing => ("Installing Vellum...".to_owned(), None),
    }
}

#[cfg(any(target_os = "macos", windows))]
struct Shared {
    stage: BootstrapStage,
    done: Option<Result<String, BootstrapError>>,
}

#[cfg(target_os = "macos")]
fn make_macos_progress_window(
    mtm: objc2::MainThreadMarker,
) -> (
    objc2::rc::Retained<objc2_app_kit::NSWindow>,
    objc2::rc::Retained<objc2_app_kit::NSTextField>,
    objc2::rc::Retained<objc2_app_kit::NSProgressIndicator>,
) {
    use objc2::MainThreadOnly;
    use objc2_app_kit::{
        NSBackingStoreType, NSProgressIndicator, NSProgressIndicatorStyle, NSTextField, NSWindow,
        NSWindowStyleMask,
    };
    use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

    let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(400.0, 116.0));
    let style = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable;
    // SAFETY: created and used only on the main thread (`mtm`), closed before returning.
    #[expect(unsafe_code, reason = "creating a native AppKit progress window")]
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            frame,
            style,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    window.setTitle(&NSString::from_str("Vellum"));
    #[expect(
        unsafe_code,
        reason = "keeping the window alive until explicitly closed"
    )]
    unsafe {
        window.setReleasedWhenClosed(false);
    }
    window.center();

    let label = NSTextField::labelWithString(&NSString::from_str("Checking for updates..."), mtm);
    label.setFrame(NSRect::new(
        NSPoint::new(24.0, 68.0),
        NSSize::new(352.0, 22.0),
    ));

    let bar = NSProgressIndicator::initWithFrame(
        NSProgressIndicator::alloc(mtm),
        NSRect::new(NSPoint::new(24.0, 34.0), NSSize::new(352.0, 20.0)),
    );
    bar.setStyle(NSProgressIndicatorStyle::Bar);
    bar.setMinValue(0.0);
    bar.setMaxValue(100.0);
    bar.setIndeterminate(true);
    // SAFETY: called on the main thread on a live `NSProgressIndicator` with `None` sender.
    #[expect(unsafe_code, reason = "animating the AppKit progress indicator")]
    unsafe {
        bar.startAnimation(None);
    }

    if let Some(content) = window.contentView() {
        content.addSubview(&label);
        content.addSubview(&bar);
    }
    window.makeKeyAndOrderFront(None);
    (window, label, bar)
}

#[cfg(target_os = "macos")]
fn run_interactive(
    config: &BootstrapConfig,
    commit_for_ua: &str,
) -> Result<String, BootstrapError> {
    use std::time::Duration;

    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy, NSEventMask};
    use objc2_foundation::{NSDate, NSDefaultRunLoopMode, NSString};

    let Some(mtm) = MainThreadMarker::new() else {
        let http = Ureq::new(commit_for_ua);
        return bootstrap(config, &http, &AtomicBool::new(false), &mut |_| {});
    };

    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    #[expect(deprecated, reason = "its replacement, `activate`, needs macOS 14")]
    app.activateIgnoringOtherApps(true);

    let (window, label, bar) = make_macos_progress_window(mtm);

    let cancel = Arc::new(AtomicBool::new(false));
    let shared = Arc::new(Mutex::new(Shared {
        stage: BootstrapStage::Checking,
        done: None,
    }));

    let worker_config = config.clone();
    let worker_ua = commit_for_ua.to_owned();
    let worker_cancel = Arc::clone(&cancel);
    let worker_shared = Arc::clone(&shared);
    let handle = std::thread::spawn(move || {
        let http = Ureq::new(&worker_ua);
        let result = bootstrap(&worker_config, &http, &worker_cancel, &mut |stage| {
            if let Ok(mut guard) = worker_shared.lock() {
                guard.stage = stage;
            }
        });
        if let Ok(mut guard) = worker_shared.lock() {
            guard.done = Some(result);
        }
    });

    let mut was_indeterminate = true;
    loop {
        if !window.isVisible() {
            cancel.store(true, Ordering::Relaxed);
        }
        let (stage, finished) = match shared.lock() {
            Ok(mut guard) => (guard.stage.clone(), guard.done.take()),
            Err(_) => break,
        };
        if let Some(result) = finished {
            window.orderOut(None);
            let _ = handle.join();
            return result;
        }
        let (text, pct) = format_stage(&stage);
        label.setStringValue(&NSString::from_str(&text));
        match pct {
            Some(p) => {
                if was_indeterminate {
                    // SAFETY: main-thread call on a live `NSProgressIndicator`.
                    #[expect(unsafe_code, reason = "stopping indeterminate AppKit animation")]
                    unsafe {
                        bar.stopAnimation(None);
                    }
                    bar.setIndeterminate(false);
                    was_indeterminate = false;
                }
                bar.setDoubleValue(f64::from(p));
            }
            None => {
                if !was_indeterminate {
                    bar.setIndeterminate(true);
                    // SAFETY: main-thread call on a live `NSProgressIndicator`.
                    #[expect(unsafe_code, reason = "starting indeterminate AppKit animation")]
                    unsafe {
                        bar.startAnimation(None);
                    }
                    was_indeterminate = true;
                }
            }
        }
        let until = NSDate::dateWithTimeIntervalSinceNow(Duration::from_millis(50).as_secs_f64());
        // SAFETY: pumping AppKit events on the main thread until the worker finishes.
        #[expect(unsafe_code, reason = "pumping AppKit events for the progress window")]
        let event = unsafe {
            app.nextEventMatchingMask_untilDate_inMode_dequeue(
                NSEventMask::Any,
                Some(&until),
                NSDefaultRunLoopMode,
                true,
            )
        };
        if let Some(event) = event {
            app.sendEvent(&event);
        }
    }

    window.orderOut(None);
    cancel.store(true, Ordering::Relaxed);
    let _ = handle.join();
    Err(BootstrapError::Cancelled)
}

#[cfg(target_os = "linux")]
fn run_interactive(
    startup: &mut Startup,
    config: &BootstrapConfig,
    commit_for_ua: &str,
) -> Result<String, BootstrapError> {
    let events = match &mut startup.events {
        Some(events) => events,
        None => startup
            .events
            .insert(new_events().map_err(BootstrapError::Failed)?),
    };
    #[cfg(feature = "test-hooks")]
    let http = Ureq::for_test_origin(commit_for_ua, &config.origin);
    #[cfg(not(feature = "test-hooks"))]
    let http = Ureq::new(commit_for_ua);
    vellum_linux_launcher::bootstrap(events, config.clone(), http)
}

#[cfg(windows)]
fn run_interactive(
    config: &BootstrapConfig,
    commit_for_ua: &str,
) -> Result<String, BootstrapError> {
    use std::ptr;
    use std::time::Duration;

    use windows_sys::Win32::UI::Controls::{
        ICC_PROGRESS_CLASS, INITCOMMONCONTROLSEX, InitCommonControlsEx, PBM_SETMARQUEE, PBM_SETPOS,
        PBM_SETRANGE32, PBS_MARQUEE,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CW_USEDEFAULT, CreateWindowExW, DestroyWindow, DispatchMessageW, GetSystemMetrics,
        IsWindow, MSG, PM_REMOVE, PeekMessageW, SM_CXSCREEN, SM_CYSCREEN, SW_SHOW, SendMessageW,
        SetWindowTextW, ShowWindow, TranslateMessage, WS_CAPTION, WS_CHILD, WS_SYSMENU, WS_VISIBLE,
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16()
            .filter(|&u| u != 0)
            .chain(std::iter::once(0))
            .collect()
    }

    let cancel = Arc::new(AtomicBool::new(false));
    let shared = Arc::new(Mutex::new(Shared {
        stage: BootstrapStage::Checking,
        done: None,
    }));

    let worker_config = config.clone();
    let worker_ua = commit_for_ua.to_owned();
    let worker_cancel = Arc::clone(&cancel);
    let worker_shared = Arc::clone(&shared);
    let handle = std::thread::spawn(move || {
        let http = Ureq::new(&worker_ua);
        let result = bootstrap(&worker_config, &http, &worker_cancel, &mut |stage| {
            if let Ok(mut guard) = worker_shared.lock() {
                guard.stage = stage;
            }
        });
        if let Ok(mut guard) = worker_shared.lock() {
            guard.done = Some(result);
        }
    });

    // SAFETY: standard Win32 window and Common Controls progress bar created and destroyed on the
    // main thread.
    #[expect(unsafe_code, reason = "showing a native Win32 progress window")]
    let result = unsafe {
        let icc = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_PROGRESS_CLASS,
        };
        InitCommonControlsEx(&icc);

        let width = 420;
        let height = 130;
        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let screen_h = GetSystemMetrics(SM_CYSCREEN);
        let x = if screen_w > width {
            (screen_w - width) / 2
        } else {
            CW_USEDEFAULT
        };
        let y = if screen_h > height {
            (screen_h - height) / 2
        } else {
            CW_USEDEFAULT
        };

        let class_name = wide("#32770");
        let title = wide("Vellum");
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            x,
            y,
            width,
            height,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );
        if hwnd.is_null() {
            let _ = handle.join();
            return shared
                .lock()
                .ok()
                .and_then(|mut g| g.done.take())
                .unwrap_or(Err(BootstrapError::Cancelled));
        }

        let static_cls = wide("STATIC");
        let initial_text = wide("Checking for updates...");
        let label = CreateWindowExW(
            0,
            static_cls.as_ptr(),
            initial_text.as_ptr(),
            WS_CHILD | WS_VISIBLE,
            20,
            18,
            364,
            22,
            hwnd,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );

        let prog_cls = wide("msctls_progress32");
        let bar = CreateWindowExW(
            0,
            prog_cls.as_ptr(),
            ptr::null(),
            WS_CHILD | WS_VISIBLE | PBS_MARQUEE,
            20,
            50,
            364,
            22,
            hwnd,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );
        SendMessageW(bar, PBM_SETRANGE32, 0, 100);
        SendMessageW(bar, PBM_SETMARQUEE, 1, 30);
        ShowWindow(hwnd, SW_SHOW);

        let mut msg: MSG = std::mem::zeroed();
        let mut marquee = true;
        let outcome = loop {
            while PeekMessageW(&mut msg, ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            if IsWindow(hwnd) == 0 {
                cancel.store(true, Ordering::Relaxed);
            }
            let (stage, finished) = match shared.lock() {
                Ok(mut guard) => (guard.stage.clone(), guard.done.take()),
                Err(_) => break Err(BootstrapError::Cancelled),
            };
            if let Some(res) = finished {
                break res;
            }
            let (text, pct) = format_stage(&stage);
            let wtext = wide(&text);
            SetWindowTextW(label, wtext.as_ptr());
            match pct {
                Some(p) => {
                    if marquee {
                        SendMessageW(bar, PBM_SETMARQUEE, 0, 0);
                        marquee = false;
                    }
                    SendMessageW(bar, PBM_SETPOS, p as usize, 0);
                }
                None => {
                    if !marquee {
                        SendMessageW(bar, PBM_SETMARQUEE, 1, 30);
                        marquee = true;
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(50));
        };
        if IsWindow(hwnd) != 0 {
            DestroyWindow(hwnd);
        }
        outcome
    };

    let _ = handle.join();
    result
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
fn run_interactive(
    config: &BootstrapConfig,
    commit_for_ua: &str,
) -> Result<String, BootstrapError> {
    let http = Ureq::new(commit_for_ua);
    bootstrap(config, &http, &AtomicBool::new(false), &mut |_| {})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_download_progress() {
        let (text, pct) = format_stage(&BootstrapStage::Downloading {
            downloaded_bytes: 5 * 1024 * 1024,
            total_bytes: 20 * 1024 * 1024,
            files_done: 1,
            files_total: 4,
        });
        assert_eq!(text, "Downloading Vellum... 5.0 / 20.0 MB");
        assert_eq!(pct, Some(25));
    }

    #[test]
    fn formats_checking_and_installing() {
        assert_eq!(
            format_stage(&BootstrapStage::Checking),
            ("Checking for updates...".to_owned(), None)
        );
        assert_eq!(
            format_stage(&BootstrapStage::Installing),
            ("Installing Vellum...".to_owned(), None)
        );
    }
}
