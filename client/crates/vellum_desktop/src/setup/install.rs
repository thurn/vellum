//! The installer's work, from its own file to a running game: it unpacks the host, downloads the
//! game files, starts the host and waits for the game's window, so that the installer's window
//! covers the whole time.
#![expect(unsafe_code, reason = "finding the started game's window")]

use std::fs::File;
use std::path::PathBuf;
use std::process::Child;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use vellum_update::{BootstrapConfig, BootstrapError, Current, Layout, bootstrap};
use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, EnumWindows, GetWindowThreadProcessId, IsWindowVisible,
};
use windows_sys::core::BOOL;

use super::Step;
use crate::selfinstall::win::{self, InstallPaths};
use crate::selfinstall::{Trailer, start_command};

/// How long the installer waits for the game's window before it closes anyway.
const GAME_WINDOW: Duration = Duration::from_secs(20);

/// Installs and starts Vellum behind the installer window. A failure is shown in that window, so
/// `Ok` also covers a player who closed it.
pub fn run(installer: PathBuf, trailer: Trailer, paths: InstallPaths) -> Result<(), String> {
    let mut events = crate::bootstrap_ui::new_events()?;
    let download = download_config()?;
    let commit = option_env!("VELLUM_COMMIT").unwrap_or("bootstrap");
    let work = move |cancel: &AtomicBool, report: &mut dyn FnMut(Step)| {
        let mut file = File::open(&installer)
            .map_err(|error| stopped(&format!("{}: {error}", installer.display())))?;
        let host = win::install_from_reader(&mut file, trailer, &paths)
            .map_err(|error| stopped(&error))?;
        // An installer that carries the game files, or a reinstall over a working copy, has
        // nothing to download. The game updates itself once it runs.
        let carried = paths.install_dir.join("seed").exists();
        if let Some(config) = &download
            && !carried
            && !installed(&config.layout)
        {
            let http = crate::bootstrap_ui::client(config, commit);
            bootstrap(config, &http, cancel, &mut |stage| report(stage.into()))
                .map_err(crate::bootstrap_ui::explain)?;
        }
        if cancel.load(Ordering::Relaxed) {
            return Err(BootstrapError::Cancelled);
        }
        report(Step::Starting);
        let game = start_command(&host, &paths.install_dir)
            .spawn()
            .map_err(|error| stopped(&format!("{}: {error}", host.display())))?;
        wait_for_window(game, cancel);
        Ok(())
    };
    match super::run(&mut events, work) {
        Ok(()) | Err(BootstrapError::Cancelled) => Ok(()),
        Err(BootstrapError::Failed(why)) => Err(why),
    }
}

fn stopped(why: &str) -> BootstrapError {
    BootstrapError::Failed(format!("Vellum could not be installed.\n{why}"))
}

/// Where the installed host will look for the game, and what to download into it.
fn download_config() -> Result<Option<BootstrapConfig>, String> {
    let options = crate::options(std::env::args().skip(1))?;
    let data = match &options.data_dir {
        Some(folder) => folder.clone(),
        None => vellum_update::installed_base().ok_or("no home folder")?,
    };
    let validator = crate::make_validator(Layout::running(&data), &options)?;
    let current = Current::read(&validator.layout().current_file())
        .ok()
        .flatten();
    let channel = options
        .channel
        .as_deref()
        .unwrap_or_else(|| vellum_update::followed_channel(current.as_ref()));
    Ok(validator.bootstrap_config(crate::bootstrap_origin(&options)?, channel.to_owned()))
}

/// Whether the update folder names a version that is on disk. The host checks it in full before
/// it loads it.
fn installed(layout: &Layout) -> bool {
    Current::read(&layout.current_file())
        .ok()
        .flatten()
        .is_some_and(|current| layout.version(&current.current).exists())
}

/// Returns once `game` shows a window, stops, or has had [`GAME_WINDOW`] to do either.
fn wait_for_window(mut game: Child, cancel: &AtomicBool) {
    // SAFETY: the call takes a process ID. It lets the game come to the front in our place.
    unsafe {
        AllowSetForegroundWindow(game.id());
    }
    let started = Instant::now();
    while started.elapsed() < GAME_WINDOW
        && !cancel.load(Ordering::Relaxed)
        && matches!(game.try_wait(), Ok(None))
        && !has_window(game.id())
    {
        std::thread::sleep(Duration::from_millis(15));
    }
}

fn has_window(process: u32) -> bool {
    struct Search {
        process: u32,
        found: bool,
    }
    unsafe extern "system" fn visit(window: HWND, search: LPARAM) -> BOOL {
        // SAFETY: `search` is the `Search` below, which outlives the enumeration, and `window`
        // is a handle Windows gave this callback.
        unsafe {
            let search = &mut *(search as *mut Search);
            let mut owner = 0;
            GetWindowThreadProcessId(window, &raw mut owner);
            search.found |= owner == search.process && IsWindowVisible(window) != 0;
            BOOL::from(!search.found)
        }
    }
    let mut search = Search {
        process,
        found: false,
    };
    // SAFETY: `visit` runs only during this call, and `search` is not used elsewhere meanwhile.
    unsafe {
        EnumWindows(Some(visit), (&raw mut search) as LPARAM);
    }
    search.found
}
