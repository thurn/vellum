//! One last step before the process ends because it was asked to stop.
//!
//! On macOS that request is `SIGTERM`, which launchd sends for `launchctl kickstart -k`,
//! `bootout` and an unload; Linux's service managers send it too. Without a handler the process ends at once; [`on_terminate`] runs
//! the step on a thread of its own and then ends the process with the same signal, so whoever
//! sent it sees the same exit as before.
//!
//! On Windows the Task Scheduler stops a task by ending its process outright, which no handler
//! can see, so [`on_terminate`] does nothing there and a stop ends the process as it always has.

use std::io;

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

/// The step to run before the process ends.
pub type LastStep = Box<dyn FnOnce() + Send + 'static>;

/// Runs `last` when the process is asked to stop, then lets it end as it would have without a
/// handler. Call it at most once per process.
pub fn on_terminate(last: LastStep) -> io::Result<()> {
    #[cfg(unix)]
    return unix::on_terminate(last);
    #[cfg(windows)]
    return windows::on_terminate(last);
}

/// Keeps this process alive through `SIGTERM`, for a wrapper that must still reap its child
/// after a signal to their whole process group ended the child. Programs it starts afterwards
/// get the default action back. `SIGKILL` still ends the process.
pub fn outlive_terminate() -> io::Result<()> {
    #[cfg(unix)]
    unix::install(unix::ignore)?;
    Ok(())
}

/// Ends the process as `SIGTERM` would have without a handler, so that its parent sees the
/// signal in its exit status. On Windows it exits with the code a shell gives that signal.
pub fn end_with_sigterm() -> ! {
    #[cfg(unix)]
    unix::end_with_sigterm();
    #[cfg(windows)]
    std::process::exit(SIGTERM_EXIT);
}

/// The exit code a shell gives a command that `SIGTERM` ended.
pub const SIGTERM_EXIT: i32 = 128 + 15;

#[cfg(all(test, unix))]
#[path = "terminate/tests.rs"]
mod tests;
