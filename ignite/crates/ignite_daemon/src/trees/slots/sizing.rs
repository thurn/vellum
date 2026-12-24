//! The size of a tree's build outputs, measured once after they change and shared by every build
//! that starts before they change again.

use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use ignite_core::ids::TreeId;

use super::super::{Trees, disk};
use super::Locked;

type Outcome = Result<Arc<disk::Measurement>, String>;

/// One walk of a tree's output directories, running or finished.
#[derive(Default)]
pub(super) struct Sizing {
    outcome: Mutex<Option<Outcome>>,
    ended: Condvar,
}

impl Sizing {
    fn finish(&self, outcome: Outcome) {
        let mut held = self.outcome.lock().unwrap_or_else(PoisonError::into_inner);
        held.get_or_insert(outcome);
        self.ended.notify_all();
    }

    /// Waits up to `how_long` for the walk to end. `None` while it runs.
    pub(super) fn wait(&self, how_long: Duration) -> Option<Outcome> {
        let held = self.outcome.lock().unwrap_or_else(PoisonError::into_inner);
        self.ended
            .wait_timeout_while(held, how_long, |outcome| outcome.is_none())
            .unwrap_or_else(PoisonError::into_inner)
            .0
            .clone()
    }
}

/// Ends the walk as failed if its thread panics, so no build waits for it forever.
struct Walk(Arc<Sizing>);

impl Drop for Walk {
    fn drop(&mut self) {
        self.0.finish(Err("the measurement stopped".to_owned()));
    }
}

impl Trees {
    /// The running or finished measurement of `tree`'s outputs in `dirs`, started now when there
    /// is none, as after a daemon restart or a cleanup.
    pub(super) fn sizing(&self, tree: &TreeId, dirs: Vec<PathBuf>) -> io::Result<Arc<Sizing>> {
        let mut locked = self.lock();
        if let Some(sizing) = locked.build_space.sizes.get(tree) {
            return Ok(Arc::clone(sizing));
        }
        start(&mut locked, tree, dirs, None)
    }

    /// Forgets `sizing` unless a later measurement has replaced it, so that the next build
    /// measures the tree again.
    pub(super) fn forget_sizing(&self, tree: &TreeId, sizing: &Arc<Sizing>) {
        let sizes = &mut self.lock().build_space.sizes;
        if sizes
            .get(tree)
            .is_some_and(|held| Arc::ptr_eq(held, sizing))
        {
            sizes.remove(tree);
        }
    }
}

/// Measures `dirs` on a thread of its own, in place of any earlier measurement of `tree`.
/// `log` is the output of the successful Cargo command that wrote them.
pub(super) fn start(
    locked: &mut Locked,
    tree: &TreeId,
    dirs: Vec<PathBuf>,
    log: Option<PathBuf>,
) -> io::Result<Arc<Sizing>> {
    locked.build_space.sizes.remove(tree);
    let sizing = Arc::new(Sizing::default());
    let walk = Walk(Arc::clone(&sizing));
    thread::Builder::new()
        .name(format!("measure-{tree}"))
        .spawn(move || {
            let measured = disk::Measurement::read(&dirs, log.as_deref());
            walk.0
                .finish(measured.map(Arc::new).map_err(|error| error.to_string()));
        })?;
    locked
        .build_space
        .sizes
        .insert(tree.clone(), Arc::clone(&sizing));
    Ok(sizing)
}
