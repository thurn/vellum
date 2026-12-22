//! Handles the child process started by the library's native crash reporter or hang watchdog.

use std::ffi::CString;
use std::path::{Path, PathBuf};

use vellum_update::Layout;

use crate::ffi::{Api, VELLUM_STATUS_FAILED};
use crate::library::{SeedAnchor, Source, Validator, seed_anchor};

/// The first argument of a crash-monitor invocation. Installed libraries start the host with it.
const FLAG: &str = "--crash-monitor";

/// The arguments after [`FLAG`]: the socket, the data folder and the running version folder.
fn monitor_arguments(
    mut args: impl Iterator<Item = std::ffi::OsString>,
) -> Result<(std::ffi::OsString, PathBuf, PathBuf), String> {
    let socket = args.next().ok_or("the crash monitor needs a socket")?;
    let base = PathBuf::from(
        args.next()
            .ok_or("the crash monitor needs the data folder")?,
    );
    let version = PathBuf::from(
        args.next()
            .ok_or("the crash monitor needs the version folder")?,
    );
    Ok((socket, base, version))
}

/// A relaunch request names the hung parent. A dump monitor instead receives the socket,
/// installation base and running version folder. Neither loads a client in this process.
pub fn run_if_requested() -> Option<Result<(), String>> {
    let mut args = std::env::args_os().skip(1);
    if args.next()? != FLAG {
        return None;
    }
    Some((|| {
        let executable = std::env::current_exe().map_err(|error| error.to_string())?;
        let mut args = args.peekable();
        if args.next_if(|arg| arg == "relaunch").is_some() {
            let parent = args
                .next()
                .and_then(|pid| pid.to_str()?.parse().ok())
                .ok_or("relaunch needs the parent's process id")?;
            let mut command = std::process::Command::new(executable);
            command.arg("--recovery");
            #[cfg(feature = "test-hooks")]
            forward_offscreen(&mut command, args)?;
            wait_for_parent(parent)?;
            return command
                .spawn()
                .map(|_| ())
                .map_err(|error| error.to_string());
        }
        let (socket, base, version) = monitor_arguments(args)?;
        let layout = Layout::running(&base);
        let anchor = seed_anchor(&executable);
        let source = source(&layout, anchor, &version)?;
        let validator = Validator::production(layout);
        let library = validator.validate(&source)?;
        let api = Api::load(&library)?;
        let serve = api
            .vellum_crash_monitor
            .ok_or("the library has no crash monitor")?;
        let socket = CString::new(socket.to_str().ok_or("the monitor socket is not UTF-8")?)
            .map_err(|error| error.to_string())?;
        // SAFETY: the socket is a NUL-terminated UTF-8 string that outlives the call.
        #[expect(unsafe_code, reason = "runs the library's exported crash monitor")]
        let status = unsafe { serve(socket.as_ptr()) };
        if status == VELLUM_STATUS_FAILED {
            return Err("the crash monitor failed".into());
        }
        Ok(())
    })())
}

/// The new host must be able to take the same profile lock. The parent may already
/// have exited by the time the monitor reaches this point.
#[cfg(unix)]
fn wait_for_parent(parent: u32) -> Result<(), String> {
    if parent == 0 {
        return Err("invalid parent process id".into());
    }
    while std::os::unix::process::parent_id() == parent {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    Ok(())
}

#[cfg(windows)]
fn wait_for_parent(parent: u32) -> Result<(), String> {
    use windows_sys::Win32::Foundation::{CloseHandle, ERROR_INVALID_PARAMETER, WAIT_OBJECT_0};
    use windows_sys::Win32::System::Threading::{
        INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
    };

    // SAFETY: we only wait on the handle we open, then close it exactly once.
    #[expect(unsafe_code, reason = "Windows process handles signal process exit")]
    unsafe {
        let handle = OpenProcess(PROCESS_SYNCHRONIZE, 0, parent);
        if handle.is_null() {
            let error = std::io::Error::last_os_error();
            return if error.raw_os_error() == Some(ERROR_INVALID_PARAMETER.cast_signed()) {
                Ok(())
            } else {
                Err(error.to_string())
            };
        }
        let result = WaitForSingleObject(handle, INFINITE);
        CloseHandle(handle);
        if result != WAIT_OBJECT_0 {
            return Err("could not wait for the hung host to exit".into());
        }
    }
    Ok(())
}

/// Keep the replacement headless and on the test installation. Never repeat the fault.
#[cfg(feature = "test-hooks")]
fn forward_offscreen(
    command: &mut std::process::Command,
    args: impl Iterator<Item = std::ffi::OsString>,
) -> Result<(), String> {
    let options = crate::options(args.map(|arg| arg.to_string_lossy().into_owned()))?;
    if !options.offscreen {
        return Err("a test relaunch needs --offscreen".into());
    }
    command.arg("--offscreen");
    if let Some(ms) = options.for_ms {
        command.arg("--for").arg(ms.to_string());
    }
    for (flag, value) in [
        ("--library", options.library),
        ("--data-dir", options.data_dir),
        ("--public-key", options.public_key),
    ] {
        if let Some(value) = value {
            command.arg(flag).arg(value);
        }
    }
    Ok(())
}

pub(crate) fn source(
    layout: &Layout,
    anchor: SeedAnchor,
    version: &Path,
) -> Result<Source, String> {
    // The child never loads a library by an arbitrary path from its command line. The path
    // identifies either the seed or a commit that still has to pass the normal validation.
    if std::fs::canonicalize(&anchor.version_dir).is_ok_and(|seed| seed == version) {
        return Ok(Source::Seed(anchor));
    }
    let versions = std::fs::canonicalize(layout.versions()).map_err(|error| error.to_string())?;
    let commit = version
        .strip_prefix(versions)
        .ok()
        .filter(|path| path.components().count() == 1)
        .and_then(Path::to_str)
        .ok_or("the crash monitor's version is outside the installation")?;
    Ok(Source::Version(commit.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Installed libraries start the host as `--crash-monitor <socket> <base> <version>`, and
    /// installed hosts parse exactly that. A change to it needs a new installer for every
    /// tester, because a library update cannot change an installed host.
    #[test]
    fn the_crash_monitor_arguments_are_frozen() {
        assert_eq!(FLAG, "--crash-monitor");
        let args = ["sock", "base", "version"].map(std::ffi::OsString::from);
        let (socket, base, version) = monitor_arguments(args.into_iter()).unwrap();
        assert_eq!(socket, "sock");
        assert_eq!(base, PathBuf::from("base"));
        assert_eq!(version, PathBuf::from("version"));
        assert!(
            monitor_arguments(["sock", "base"].map(std::ffi::OsString::from).into_iter()).is_err()
        );
    }

    #[cfg(feature = "test-hooks")]
    #[test]
    fn the_replacement_keeps_the_test_installation_and_omits_the_fault() {
        let mut command = std::process::Command::new("host");
        let args = [
            "--offscreen",
            "--hang-frame",
            "--for",
            "45000",
            "--data-dir",
            "test data",
            "--library",
            "client",
        ];
        forward_offscreen(&mut command, args.into_iter().map(std::ffi::OsString::from)).unwrap();
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            [
                "--offscreen",
                "--for",
                "45000",
                "--library",
                "client",
                "--data-dir",
                "test data"
            ]
        );
    }

    #[test]
    fn the_child_identifies_the_seed_or_installed_version() {
        let scratch = crate::support::Scratch::new("monitor-version");
        let layout = Layout::new(scratch.path());
        let anchor = SeedAnchor {
            library_dir: scratch.path().join("libraries"),
            version_dir: scratch.path().join("seed"),
        };
        let version = layout.version("abcdef");
        for dir in [&version, &anchor.version_dir] {
            std::fs::create_dir_all(dir).unwrap();
        }
        assert_eq!(
            source(
                &layout,
                anchor.clone(),
                &anchor.version_dir.canonicalize().unwrap()
            )
            .unwrap(),
            Source::Seed(anchor.clone()),
        );
        assert_eq!(
            source(&layout, anchor.clone(), &version.canonicalize().unwrap()).unwrap(),
            Source::Version("abcdef".to_owned()),
        );
        assert!(source(&layout, anchor, scratch.path()).is_err());
    }
}
