//! Part of a command's work that ends early, while the command itself goes on.
//!
//! A landing's gate lists its families and builds what listing needs beside its lint checks
//! (`checks/early.rs`). When a lint check fails, the landing is refused, and nothing needs the
//! listing or its builds any more. The command must still report the refusal, so its activity
//! cannot be asked to stop. The gate instead raises a flag of type [`Leave`] that the listing's
//! threads have entered, and each build they wait for asks [`canceller`] whether to end.
//!
//! A build that another command waits for goes on: [`keeping`] names the build whose waiters are
//! counted. The same holds once the command that started the build has finished.

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Raised once the work under it is no longer wanted.
pub(crate) type Leave = Arc<AtomicBool>;

/// A build that may outlast the request that started it.
pub(crate) trait Kept: Send + Sync {
    /// Whether the build goes on although its own requester is gone, because another request
    /// waits for it. `stopped` says that the requester was asked to stop, which ends the build
    /// in any case. After the first no, the answer stays no.
    fn kept(&self, stopped: bool) -> bool;
}

thread_local! {
    static LEAVES: RefCell<Vec<Leave>> = const { RefCell::new(Vec::new()) };
    static KEPT: RefCell<Vec<Arc<dyn Kept>>> = const { RefCell::new(Vec::new()) };
}

/// Work entered on this thread; leaves it when dropped.
pub(crate) struct Entered {
    leaves: usize,
    kept: usize,
}

impl Drop for Entered {
    fn drop(&mut self) {
        LEAVES.with(|l| l.borrow_mut().truncate(self.leaves));
        KEPT.with(|k| k.borrow_mut().truncate(self.kept));
    }
}

fn entered() -> Entered {
    Entered {
        leaves: LEAVES.with(|l| l.borrow().len()),
        kept: KEPT.with(|k| k.borrow().len()),
    }
}

/// The flags this thread's work ends for, to enter on a thread it starts.
pub(crate) fn flags() -> Vec<Leave> {
    LEAVES.with(|l| l.borrow().clone())
}

/// Ends this thread's work, until the guard is dropped, once one of `flags` is raised.
pub(crate) fn enter(flags: &[Leave]) -> Entered {
    let guard = entered();
    LEAVES.with(|l| l.borrow_mut().extend_from_slice(flags));
    guard
}

/// Until the guard is dropped, this thread's work is the build `kept`.
pub(crate) fn keeping(kept: Arc<dyn Kept>) -> Entered {
    let guard = entered();
    KEPT.with(|k| k.borrow_mut().push(kept));
    guard
}

fn raised(flags: &[Leave]) -> bool {
    flags.iter().any(|flag| flag.load(Ordering::SeqCst))
}

/// Whether this thread's work is no longer wanted.
pub(crate) fn left() -> bool {
    LEAVES.with(|l| raised(&l.borrow()))
}

/// Says, on any thread, whether the calling thread's work must end: its command was asked to
/// stop, or its command finished or left it and nobody else waits for the build it makes.
pub(crate) fn canceller() -> impl Fn() -> bool + Send + Sync + use<> {
    let activity = super::current();
    let flags = flags();
    let kept = KEPT.with(|k| k.borrow().last().cloned());
    move || {
        let gone = raised(&flags) || activity.as_ref().is_some_and(|a| a.cancelled());
        gone && !kept
            .as_ref()
            .is_some_and(|kept| kept.kept(activity.as_ref().is_some_and(|a| a.stop_requested())))
    }
}
