//! What one process can hold only once, and who may open it.
//!
//! A live update loads the new release's `vellum_client` library into the running desktop host
//! and builds its client while the old library's client still runs (a "staged" library). The two
//! share one process, so anything a process can hold only once must wait until the old library
//! has retired, which the host reports through `Feed::retired`. Opening one early broke the
//! live update three ways: the new crash handler was detached when the old one put back what it
//! had found, two uploaders sent from one telemetry spool, and the console endpoint could not be
//! bound. Each function that opens such a resource takes a [`ProcessClaim`], which only a library
//! that owns its process can have:
//!
//! - the crash handler and its monitor (`telemetry::Hooks::watch_native_crashes`),
//! - sending from the telemetry spool (`telemetry::Hooks::start_with`, which starts the uploader
//!   held without a claim, and `Hooks::retired`, which releases it),
//! - the desktop console endpoint (`run::start_console_socket` and `run::open_socket`).
//!
//! A new resource of this kind takes a claim too, so that a staged library cannot open it before
//! the old one retires. The settings lock is not one: `settings::Saver` takes it again at each
//! save until it has it.

/// Proof that this library owns its process: either no other library was running when it
/// started, or the library it replaced has retired. Only the constructors below make one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ProcessClaim(());

impl ProcessClaim {
    /// The claim of a library that starts alone in its process: `None` for one that a live
    /// update prepared (`staged`) while the old library still runs, which claims the process
    /// only in [`ProcessClaim::retired`].
    pub(crate) fn at_start(staged: bool) -> Option<Self> {
        (!staged).then_some(Self(()))
    }

    /// The claim of a run that never shares its process with another library: the `vellum`
    /// binary, and telemetry started outside a live feed.
    pub(crate) fn sole() -> Self {
        Self(())
    }

    /// The claim a staged library takes once the host reports that the old library has retired.
    #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
    pub(super) fn retired() -> Self {
        Self(())
    }
}
