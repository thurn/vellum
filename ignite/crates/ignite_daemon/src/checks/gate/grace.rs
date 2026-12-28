//! The time a landing's gate goes on for after its first confirmed failure, to name the others.
//!
//! The gate used to end every command at its first confirmed failure, so a change with two faults
//! was refused twice, and each refusal cost its worker a fix and another landing. In the 24 hours
//! to 6:35 AM Pacific on December 25, 2026, among the 98 landings that took over an hour, 34
//! refusals for a failed check came straight after another refusal of the same ticket. They took
//! 10.5 hours, with 6.0 hours between the attempts.
//!
//! The gate now lets the checks go on whose products are already built, for [`LIMIT_S`] seconds.
//! It builds and lists nothing more, because either can take longer than the refusal is worth. A
//! landing in a cloud container has the machine to itself. On a fleet machine the time ends as
//! soon as a command waits for cores, also when that command is one of this gate's: no core is
//! free then. A landing that is stopped, or whose change conflicts with `staging`, ends its
//! commands through its activity, as before the first failure.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use ignite_core::time::Timestamp;
use ignite_core::traits::{Clock, Launcher};

use crate::server::Context;

/// The seconds the gate looks for more failures after the first.
pub(in crate::checks) const LIMIT_S: f64 = 180.0;

/// The seconds between two questions whether a command waits for cores. Every running command
/// polls [`Grace::over`] several times a second, and each question is a call to the daemon.
const ASK_EVERY_S: f64 = 1.0;

pub(in crate::checks) struct Grace {
    /// Raised once the time is over.
    stop: AtomicBool,
    /// Train gates stop waiting for builds as soon as either side fails.
    builds: crate::steps::leave::Leave,
    began: Mutex<Option<Timestamp>>,
    /// When the launcher last said that no command waits for cores.
    asked: Mutex<Option<Timestamp>>,
    /// Whether nothing else uses this machine's cores.
    alone: bool,
    clock: Arc<dyn Clock>,
    launcher: Arc<dyn Launcher>,
}

impl Grace {
    pub(in crate::checks) fn new(ctx: &Context) -> Self {
        Self {
            stop: AtomicBool::new(false),
            builds: Arc::default(),
            began: Mutex::new(None),
            asked: Mutex::new(None),
            alone: crate::land::publish::is_cloud(ctx),
            clock: ctx.clock.clone(),
            launcher: ctx.launcher.clone(),
        }
    }

    pub(super) fn watch_builds(&self) -> crate::steps::leave::Entered {
        crate::steps::leave::enter(std::slice::from_ref(&self.builds))
    }

    pub(in crate::checks) fn flag(&self) -> &AtomicBool {
        &self.stop
    }

    /// Whether families may share the time. On a fleet machine they take turns, because two that
    /// ask for the last cores would make each other look like other work that waits.
    pub(super) fn side_by_side(&self) -> bool {
        self.alone
    }

    /// Starts the time at a confirmed failure, and says whether it is the first.
    pub(in crate::checks) fn begin(&self) -> bool {
        let mut began = self.began.lock().unwrap_or_else(PoisonError::into_inner);
        let first = began.is_none();
        began.get_or_insert_with(|| self.clock.now());
        self.builds.store(true, Ordering::SeqCst);
        first
    }

    fn start(&self) -> Option<Timestamp> {
        *self.began.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether a failure is confirmed.
    pub(in crate::checks) fn began(&self) -> bool {
        self.start().is_some()
    }

    /// Whether the gate must end what still runs. Once true, it stays true.
    pub(in crate::checks) fn over(&self) -> bool {
        if self.stop.load(Ordering::SeqCst) {
            return true;
        }
        let Some(began) = self.start() else {
            return false;
        };
        let now = self.clock.now();
        let over = now.seconds_since(began) >= LIMIT_S || (!self.alone && self.cores_wanted(now));
        if over {
            self.stop.store(true, Ordering::SeqCst);
        }
        over
    }

    fn cores_wanted(&self, now: Timestamp) -> bool {
        let mut asked = self.asked.lock().unwrap_or_else(PoisonError::into_inner);
        if asked.is_some_and(|at| now.seconds_since(at) < ASK_EVERY_S) {
            return false;
        }
        *asked = Some(now);
        self.launcher.cores_wanted()
    }
}
