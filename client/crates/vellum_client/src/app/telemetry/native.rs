//! The monitor of native crashes on the desktop (`vellum_telemetry::minidump`): starting it,
//! telling it what changed, and, in a library that a live update prepared while the old library
//! still ran, starting it only after the old library has retired.
//!
//! The crash handler is one per process: signal handlers on Linux, the unhandled-exception
//! filter on Windows and the task's exception ports on macOS. Each library links its own copy of
//! the `crash-handler` crate, so the replacement's handler attaches even while the old one is
//! attached. When the old library retires, its handler detaches and puts back the handlers it
//! found when it attached, which removes the replacement's, so native crashes went unreported
//! until the next launch. Worse, the replacement's handler would have chained to the old
//! library's code after that library was unloaded. So a prepared library attaches its handler
//! in `Hooks::retired`, which takes the `ProcessClaim` made when the host reports that the old
//! library has been closed (`crate::app::process`). Until then the old library's handler
//! reports a crash. Between its detaching and the new one attaching, while the new monitor
//! starts (well under a second), a native crash goes unreported.

use std::ffi::OsString;
use std::sync::mpsc::{Receiver, channel};

use super::{Hooks, Native};
use crate::app::process::ProcessClaim;

/// The crash monitor of a library that a live update prepared, which starts after the old
/// library retires.
#[derive(Default)]
pub(super) struct Deferred {
    /// The arguments for the monitor's command line, kept until the old library retires.
    args: Option<Vec<OsString>>,
    /// The worker that starts the monitor, which may wait seconds for it to listen.
    starting: Option<Receiver<Option<Native>>>,
}

impl Drop for Deferred {
    /// Waits for the worker, so that it never runs this library's code after the library
    /// is unloaded.
    fn drop(&mut self) {
        if let Some(starting) = self.starting.take() {
            drop(starting.recv());
        }
    }
}

impl Hooks {
    /// Starts the monitor of native crashes and attaches the crash handler, before the window
    /// is created. A shipped desktop host receives the base and version directories after its
    /// monitor flag and socket, so it can load the same validated version in the child.
    pub(super) fn watch_native_crashes(&mut self, args: &[&std::ffi::OsStr], _: ProcessClaim) {
        let Some(telemetry) = &self.telemetry else {
            return;
        };
        if let Some(executable) = executable() {
            self.native = telemetry.watch_native_crashes(&executable, args);
        }
    }

    /// Keeps the monitor's `args` for [`Hooks::retired`] instead of starting it now, for a
    /// library that a live update prepared while the old library still runs.
    pub(super) fn defer_native_crashes(&mut self, args: &[&std::ffi::OsStr]) {
        if self.telemetry.is_some() {
            self.deferred.args = Some(args.iter().map(|&arg| arg.to_owned()).collect());
        }
    }

    /// The old library has retired: lets the uploader send, which a prepared library starts
    /// held, and starts the crash monitor that [`Hooks::defer_native_crashes`] kept back.
    /// Starting the monitor waits for its process to listen, so a worker does it, and
    /// [`Hooks::poll_native`] takes the result.
    pub(crate) fn retired(&mut self, _: ProcessClaim) {
        let Some(telemetry) = &self.telemetry else {
            return;
        };
        telemetry.release();
        let Some(args) = self.deferred.args.take() else {
            return;
        };
        let telemetry = std::sync::Arc::clone(telemetry);
        let (send, receive) = channel();
        self.deferred.starting = Some(receive);
        vellum_host::spawn_named("crash monitor", move || {
            let args: Vec<&std::ffi::OsStr> = args.iter().map(OsString::as_os_str).collect();
            let watch = executable().and_then(|exe| telemetry.watch_native_crashes(&exe, &args));
            let _ = send.send(watch);
        });
    }

    /// Takes the crash monitor that [`Hooks::retired`] started, once it is ready, and tells it
    /// the current consent and properties, which may have changed while it started.
    pub fn poll_native(&mut self) {
        let Some(starting) = &self.deferred.starting else {
            return;
        };
        let Ok(watch) = starting.try_recv() else {
            return;
        };
        self.deferred.starting = None;
        self.native = watch;
        self.update_native();
    }

    /// Tells the monitor of native crashes what changed: the consent, the install id or the
    /// common properties.
    pub(super) fn update_native(&self) {
        if let (Some(native), Some(telemetry)) = (&self.native, &self.telemetry) {
            native.update(telemetry);
        }
    }
}

/// The running executable, which the monitor process runs, or `None`, journaled, when the
/// system cannot say.
fn executable() -> Option<std::path::PathBuf> {
    std::env::current_exe()
        .map_err(|error| {
            vellum_session::journal::warn(
                "telemetry",
                "the app's executable could not be found, so native crashes are not reported",
                serde_json::json!({ "error": error.to_string() }),
            );
        })
        .ok()
}
