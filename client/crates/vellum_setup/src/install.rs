//! The installer's work, from its command line to a running game: it downloads the host and the
//! game, registers them with Windows, starts the host and waits for the game's window, so that the
//! installer's window covers the whole time.
#![expect(unsafe_code, reason = "finding the started game's window")]

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use vellum_update::fetch::Ureq;
use vellum_update::{
    BootstrapConfig, BootstrapError, Keys, Layout, PUBLIC_CHANNEL, UPDATE_HOST, setup,
};
use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, EnumWindows, GetWindowThreadProcessId, IsWindowVisible,
};
use windows_sys::core::BOOL;

use crate::system::{self, InstallPaths};
use crate::{Step, running, window};

/// How long the installer waits for the game's window before it closes anyway.
const GAME_WINDOW: Duration = Duration::from_secs(20);

/// What the command line asked for.
#[derive(Default)]
pub struct Options {
    /// Install with no window and do not start the game (`/silent`), for package managers. The
    /// exit status says whether it worked.
    pub silent: bool,
    #[cfg(feature = "test-hooks")]
    test: TestOptions,
}

/// A test installs from a server of its own, and passes the whole command line on to the host.
#[cfg(feature = "test-hooks")]
#[derive(Default)]
struct TestOptions {
    public_key: Option<PathBuf>,
    origin: Option<String>,
    data_dir: Option<PathBuf>,
    arguments: Vec<OsString>,
}

impl Options {
    /// Reads the command line. A flag it does not know is ignored, since nobody can teach a
    /// published installer a new one.
    pub fn parse(arguments: impl IntoIterator<Item = OsString>) -> Options {
        let arguments: Vec<OsString> = arguments.into_iter().collect();
        let mut options = Options::default();
        for argument in &arguments {
            let argument = argument.to_string_lossy().to_ascii_lowercase();
            options.silent |= matches!(argument.as_str(), "/silent" | "--silent" | "/s");
        }
        #[cfg(feature = "test-hooks")]
        {
            let value = |flag: &str| {
                let at = arguments.iter().position(|argument| argument == flag)?;
                arguments.get(at + 1).cloned()
            };
            options.test = TestOptions {
                public_key: value("--public-key").map(PathBuf::from),
                origin: value("--update-origin").and_then(|origin| origin.into_string().ok()),
                data_dir: value("--data-dir").map(PathBuf::from),
                arguments,
            };
        }
        options
    }

    fn data_dir(&self) -> Result<PathBuf, BootstrapError> {
        #[cfg(feature = "test-hooks")]
        if let Some(folder) = &self.test.data_dir {
            return Ok(folder.clone());
        }
        vellum_update::installed_base().ok_or_else(|| stopped("no home folder"))
    }

    fn origin(&self) -> String {
        #[cfg(feature = "test-hooks")]
        if let Some(origin) = &self.test.origin {
            return origin.clone();
        }
        format!("https://{UPDATE_HOST}")
    }

    fn keys(&self) -> Result<Keys, BootstrapError> {
        #[cfg(feature = "test-hooks")]
        if let Some(path) = &self.test.public_key {
            let text =
                std::fs::read_to_string(path).map_err(|error| stopped(&error.to_string()))?;
            let key = vellum_update::PublicKey::parse(&text).map_err(|error| stopped(&error))?;
            return Ok(Keys::one(key));
        }
        Ok(Keys::compiled())
    }

    fn client(&self) -> Ureq {
        let commit = option_env!("VELLUM_COMMIT").unwrap_or("setup");
        #[cfg(feature = "test-hooks")]
        if let Some(origin) = &self.test.origin {
            return Ureq::for_test_origin(commit, origin);
        }
        Ureq::for_setup(commit)
    }

    /// The command that starts the installed host.
    fn host(&self, paths: &InstallPaths) -> Command {
        let mut command = Command::new(paths.host());
        command.current_dir(&paths.install_dir);
        #[cfg(feature = "test-hooks")]
        command.args(&self.test.arguments);
        command
    }

    /// Whether to open no window. A test's installer never does, and then waits for the host, so
    /// that the test sees the host's output and exit status.
    fn headless(&self) -> bool {
        self.silent || std::env::var_os(vellum_dialog::NO_DIALOG).is_some()
    }
}

/// Installs Vellum, and unless `options` is silent starts it. A failure is shown in the
/// installer's window, so `Ok` also covers a player who closed it.
pub fn run(options: Options) -> Result<(), String> {
    let done = if options.headless() {
        install(&options, &AtomicBool::new(false), &mut |_| {}).and_then(|paths| {
            if options.silent {
                return Ok(());
            }
            let status = options
                .host(&paths)
                .status()
                .map_err(|e| stopped(&e.to_string()))?;
            if status.success() {
                Ok(())
            } else {
                Err(BootstrapError::Failed(format!(
                    "the host exited with {status}"
                )))
            }
        })
    } else {
        let mut events = winit::event_loop::EventLoop::new()
            .map_err(|error| format!("no event loop: {error}"))?;
        window::run(&mut events, move |cancel, report| {
            let paths = install(&options, cancel, report)?;
            report(Step::Starting);
            let game = options
                .host(&paths)
                .spawn()
                .map_err(|error| stopped(&format!("{}: {error}", paths.host().display())))?;
            wait_for_window(game, cancel);
            Ok(())
        })
    };
    match done {
        Ok(()) | Err(BootstrapError::Cancelled) => Ok(()),
        Err(BootstrapError::Failed(why)) => Err(why),
    }
}

/// Installs the newest release, over any that is there, and registers it with Windows. The result
/// goes to `logs/setup.log` in the data folder, because a silent install shows nothing and a
/// Windows program has no console to print to.
fn install(
    options: &Options,
    cancel: &AtomicBool,
    report: &mut dyn FnMut(Step),
) -> Result<InstallPaths, BootstrapError> {
    let data = options.data_dir()?;
    let done = install_in(&data, options, cancel, report);
    let result = match &done {
        Ok((_, serial)) => format!("Installed release {serial}."),
        Err(error) => error.to_string(),
    };
    let logs = data.join("logs");
    let commit = option_env!("VELLUM_COMMIT").unwrap_or("setup");
    // The log is only a help, so an install does not fail for it.
    let _ = std::fs::create_dir_all(&logs).and_then(|()| {
        std::fs::write(
            logs.join("setup.log"),
            format!("Vellum installer {commit}\n{result}\n"),
        )
    });
    done.map(|(paths, _)| paths)
}

fn install_in(
    data: &Path,
    options: &Options,
    cancel: &AtomicBool,
    report: &mut dyn FnMut(Step),
) -> Result<(InstallPaths, u64), BootstrapError> {
    if running::is_running(data) {
        return Err(BootstrapError::Failed(
            "Quit Vellum before installing it again.".to_owned(),
        ));
    }
    let paths = system::install_paths().map_err(|error| stopped(&error))?;
    let config = BootstrapConfig {
        origin: options.origin(),
        channel: PUBLIC_CHANNEL.to_owned(),
        platform: "windows-x64".to_owned(),
        interface_major: 0,
        keys: options.keys()?,
        layout: Layout::running(data),
    };
    let serial = setup::install(
        &config,
        &paths.host(),
        false,
        &options.client(),
        cancel,
        &mut |progress| report(progress.into()),
    )
    .map_err(setup::explain)?;
    system::register(&paths, &serial.to_string()).map_err(|error| stopped(&error))?;
    Ok((paths, serial))
}

fn stopped(why: &str) -> BootstrapError {
    BootstrapError::Failed(format!("Vellum could not be installed.\n{why}"))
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
