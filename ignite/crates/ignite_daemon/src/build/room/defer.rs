//! A build in a cloud checkout that is short of disk space while a command reads the checkout.
//!
//! The build needs outputs deleted, and nothing is deleted under a reader. It waits a short time
//! for the reader, because most commands end within seconds. It used to fail after that as if the
//! machine were broken: on December 28, 2026 one landing gave Clippy up after 30 seconds beside
//! a check with 4.8 GB free, reported 90 checks without a verdict, and lost a pass of 93 minutes.
//!
//! So a refusal says whether a reader caused it ([`Refusal::Busy`]). Such a build gives up its
//! slot, room and outputs, so that other builds and checks go on. It waits until the reader ends
//! and asks for room again. A shortage that outlasts the reader refuses the build.
//!
//! When the reader is one of Ignite's checks or builds, the wait lasts as long as that does. The
//! wait used to end after [`READER_WAIT_S`] in every case: on December 30, 2026 a landing's
//! Clippy check used the checkout for longer than that, so the build of Ignite's tests was
//! refused, and the landing lost a pass for which it had waited 1,473 seconds. Any other reader,
//! such as a program left open in the checkout, still refuses the build after that time.
//!
//! A landing that holds the `staging` lease for its checks frees it when it sees the wait
//! ([`awaits_reader`]), because no other landing should wait for a reader in this checkout.

use std::cell::Cell;
use std::fmt;

use ignite_core::protocol::hub::DiskObservation;
use ignite_core::protocol::leases::TURN_LIMIT_S;
use ignite_core::traits::{BuildResult, Error};

use super::super::flight::FlightGuard;
use super::super::{BuildManager, NOT_STARTED, Plan};
use super::PreparedBuild;

/// How long a deferred build waits for readers of its checkout that are not checks or builds: no
/// longer than a landing may hold the `staging` lease.
const READER_WAIT_S: f64 = TURN_LIMIT_S;

/// How many times one build may be deferred. Another check can start to use the checkout after
/// one reader has ended and before the build has cleaned it.
const DEFERRALS: u8 = 3;

/// Starts the text of a deferred build's wait. The text also reaches the landing's own process,
/// which has no other sign that a build is deferred.
const DEFERRED: &str = "a deferred build waits for ";

/// The text of a deferred build's wait for `reader`.
pub(crate) fn deferred_wait(reader: &str) -> String {
    format!("{DEFERRED}{reader}")
}

/// Whether the wait named `what` is that of a deferred build.
pub(crate) fn awaits_reader(what: &str) -> bool {
    what.starts_with(DEFERRED)
}

/// Why a build may not start.
#[derive(Debug)]
pub(crate) enum Refusal {
    /// A command that uses the checkout kept its outputs from being deleted. The same build may
    /// have room once the command ends.
    Busy {
        error: Error,
        /// The shortage, recorded only when the build is not tried again.
        shortage: Option<Box<DiskObservation>>,
    },
    Failed(Error),
}

impl From<Error> for Refusal {
    fn from(error: Error) -> Self {
        Self::Failed(error)
    }
}

impl From<std::io::Error> for Refusal {
    fn from(error: std::io::Error) -> Self {
        Self::Failed(error.into())
    }
}

/// The error of a refusal that is final, whose shortage is recorded.
impl From<Refusal> for Error {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::Busy { error, shortage } => {
                if let Some(shortage) = shortage {
                    crate::steps::waited::disk_refusal(*shortage);
                }
                error
            }
            Refusal::Failed(error) => error,
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Busy { error, .. } | Self::Failed(error) => error.fmt(f),
        }
    }
}

impl BuildManager {
    /// Prepares the build of `plan`, which holds none of its outputs, as
    /// [`BuildManager::prepare_space`] does. When a reader of the checkout is in the way, the
    /// build stands aside until the reader ends and then asks again, up to [`DEFERRALS`] times.
    pub(in crate::build) fn prepare_or_defer(
        &self,
        plan: &Plan,
        guard: &FlightGuard<'_>,
        stopped: &dyn Fn() -> bool,
    ) -> Result<Option<PreparedBuild>, BuildResult> {
        for _ in 0..DEFERRALS {
            match self.try_space(plan, guard, stopped) {
                Err(refusal @ Refusal::Busy { .. }) => {
                    self.wait_aside(plan, guard, refusal, stopped)?;
                }
                other => return self.admitted(plan, other),
            }
        }
        self.prepare_space(plan, guard, stopped)
    }

    /// Gives up what the build of `plan` holds until the readers that caused `refusal` have ended
    /// and it is the build's turn for its outputs again.
    fn wait_aside(
        &self,
        plan: &Plan,
        guard: &FlightGuard<'_>,
        refusal: Refusal,
        stopped: &dyn Fn() -> bool,
    ) -> Result<(), BuildResult> {
        let trees = self
            .tree_control
            .get()
            .and_then(crate::trees::TreeBuildControl::trees);
        let Some(trees) = trees else {
            return self.admitted(plan, Err(refusal)).map(drop);
        };
        let (tree, product) = (&plan.request.tree, &plan.request.product);
        eprintln!("ignite: {product} in {tree} is deferred until a reader ends: {refusal}");
        guard.stand_aside();
        let made = Cell::new(false);
        let ends = || {
            // The answer is given only once, so it is kept.
            made.set(made.get() || self.made_while_aside(plan, guard));
            made.get() || stopped()
        };
        let waited = trees.wait_for_readers(tree, READER_WAIT_S, self.probe(), &ends);
        if made.get() {
            return Err(BuildResult::Current);
        }
        if stopped() {
            return Err(self.stopped_waiting(plan, Some("the checkout's readers")));
        }
        if let Err(outlasted) = waited {
            let (first, outlasted) = (Error::from(refusal), Error::from(outlasted));
            let text = format!("{NOT_STARTED}{first}\n{outlasted}");
            return Err(self.failure(product, &text));
        }
        // Another build may have taken the outputs meanwhile.
        self.wait_for_turn(plan, guard, stopped)
    }
}
