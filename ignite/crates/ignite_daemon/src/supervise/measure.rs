//! Waiting for a command while measuring its whole process group.

use std::io;
use std::process::ExitStatus;
use std::sync::mpsc;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use ignite_os::Native;
use ignite_os::proc::{Group, Processes};
use ignite_os::usage::{ProcessUsage, TreeMeter, UsageReader};

/// How often a supervisor reads the command's descendants while it runs ("Cost in instructions"
/// in `docs/ignite.md`).
///
/// On macOS the readings are what counts the descendants' instructions: a descendant is counted
/// up to its last reading, and one that starts and ends between two readings is not counted. A
/// reading there lists only the group, so it is taken often.
///
/// On Linux a reading opens `/proc/<pid>/stat` of every process on the machine, about 1,600 on a
/// busy one, and at four a second each supervisor used 6% of a core for as long as its command
/// ran. The kernel adds the CPU time of every reaped descendant to the leader's own record, so a
/// normal command's total does not depend on the interval, and readings are taken less often.
const SAMPLE_EVERY: Duration = if cfg!(target_os = "linux") {
    Duration::from_secs(2)
} else {
    Duration::from_millis(250)
};

/// Waits for the command, sampling its group every [`SAMPLE_EVERY`], and returns its exit status
/// with the whole group's use.
pub(super) fn wait_measured(mut group: Group) -> io::Result<(ExitStatus, ProcessUsage)> {
    let meter = Arc::new(Mutex::new(TreeMeter::new(group.id, group.child.id())));
    let (stop, stopped) = mpsc::channel::<()>();
    let sampler = {
        let meter = Arc::clone(&meter);
        thread::spawn(move || {
            while let Err(mpsc::RecvTimeoutError::Timeout) = stopped.recv_timeout(SAMPLE_EVERY) {
                let _ = meter
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .sample();
            }
        })
    };
    let reaped = Native.reap(&mut group.child);
    drop(stop);
    let _ = sampler.join();
    // The leader has exited. Read what else is in its group one last time, then end it, as the
    // job object does on Windows: a process the command left running in the background must not
    // outlive it (and keep its files and cores busy).
    let _ = meter
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .sample();
    let _ = Native.end_group(&mut group);
    let (status, leader) = reaped?;
    let total = meter
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .finish(leader);
    Ok((status, total))
}
