//! Ending a staging gate or a culprit search early, once its result can no longer be used.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use crate::steps;

/// How often the watcher asks whether the gate's result can still be used.
const POLL: Duration = if cfg!(test) {
    Duration::from_millis(1)
} else {
    Duration::from_secs(20)
};

/// Runs `gate` while a thread asks `ended`, with how many times it has asked, for a reason the
/// result of `what` is of no use, and ends the gate's commands when there is one. Work that no
/// activity runs cannot be stopped, so it runs unwatched. A stop that someone else asked for
/// stays, and ends the round as usual.
pub(super) fn unless_ended<T, E: Send>(
    what: &str,
    ended: impl Fn(u32) -> Option<(E, &'static str)> + Send,
    gate: impl FnOnce() -> T,
) -> std::result::Result<T, E> {
    let Some(activity) = steps::current() else {
        return Ok(gate());
    };
    let found = Mutex::new(None);
    let (done, over) = mpsc::channel::<()>();
    let result = thread::scope(|threads| {
        let (activity, found) = (&activity, &found);
        threads.spawn(move || {
            let mut asked: u32 = 0;
            while matches!(over.recv_timeout(POLL), Err(RecvTimeoutError::Timeout)) {
                if activity.stop_requested() {
                    return;
                }
                asked += 1;
                let Some((reason, why)) = ended(asked) else {
                    continue;
                };
                if activity.stop_itself() {
                    *found.lock().unwrap_or_else(PoisonError::into_inner) = Some(reason);
                    activity.set_step(&format!("ending {what}: {why}"));
                }
                return;
            }
        });
        let result = gate();
        drop(done);
        result
    });
    match found.into_inner().unwrap_or_else(PoisonError::into_inner) {
        Some(reason) if activity.withdraw_own_stop() => Err(reason),
        _ => Ok(result),
    }
}
