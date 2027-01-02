//! Whether a release train needs this machine, which ends a sweep of deferred checks at its next
//! batch, and the record of why a sweep ended so.
//!
//! On December 28, 2026 a worker found train 55's verifier sweeping `master` after a conflict
//! that held the train was resolved, and stopped the sweep by hand. Until then neither the record
//! of a round nor its log line said why a sweep had yielded or how much it left.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use ignite_core::ids::Commit;
use ignite_core::tipround::shared::train::{Action, Operation, Phase};
use ignite_core::tipround::{TrainNeed, Yielded};
use ignite_core::traits::Result;

use super::super::families::TRAIN_POLL;
use super::super::{TipOutcome, TipVerifier, meter};
use super::{TrainPollSchedule, remote, require_running, send};
use crate::server::Context;

/// Why a background listing stopped early to free the machine or its landing tree.
pub(super) enum ListYield {
    /// A release train needs this platform at the given commit.
    Train(Commit),
    /// A landing's replay waits for a landing tree on this machine.
    Replay,
}

/// How often a background listing checks whether a landing's replay waits for a landing tree.
const REPLAY_POLL: Duration = if cfg!(test) {
    Duration::ZERO
} else {
    Duration::from_secs(2)
};

/// What a poll of the hub found about the active train.
enum Need {
    /// This canonical platform must handle the returned train need.
    Yes(Yielded),
    /// No canonical work is due. `verifying` is `false` when the hub reported no active train or
    /// a train outside `Phase::Verifying`, so neither `Action::PortableTake` nor `unsearched`
    /// can succeed.
    No { verifying: bool },
}

impl TipVerifier {
    /// The head of the train that a sweep must yield to now. It yields first to work that
    /// requires this platform, then to portable batches, even when this canonical host has no
    /// platform checks left. The next round resumes the lease taken here.
    pub(in crate::tip) fn train_waiting(&self, ctx: &Context) -> Option<Commit> {
        self.train_waiting_for(ctx, true)
    }

    /// [`TipVerifier::train_waiting`], where only `helps` makes a portable batch or a failure to
    /// search a reason to yield. Another machine runs those when this one does not, so work that
    /// loses more by stopping, such as a whole listing, leaves them.
    pub(in crate::tip) fn train_waiting_for(&self, ctx: &Context, helps: bool) -> Option<Commit> {
        let found = match self.train_need(ctx, |_| true) {
            Need::Yes(found) => Some(found),
            Need::No { verifying } if helps && verifying => {
                let selected = self.portable_candidate(ctx)?;
                Some(Yielded {
                    to: selected.commit,
                    why: TrainNeed::PortableBatch,
                })
            }
            Need::No { .. } => None,
        }?;
        let to = found.to.clone();
        *self.yielded.lock().unwrap_or_else(PoisonError::into_inner) = Some(found);
        Some(to)
    }

    /// The head of a train that this canonical platform must cut or verify now, or that waits for
    /// a recovery operation the hub offers this machine and `recovery` accepts.
    pub(super) fn train_needs(
        &self,
        ctx: &Context,
        recovery: impl Fn(&Operation) -> bool,
    ) -> Option<Commit> {
        match self.train_need(ctx, recovery) {
            Need::Yes(need) => Some(need.to),
            Need::No { .. } => None,
        }
    }

    fn train_need(&self, ctx: &Context, recovery: impl Fn(&Operation) -> bool) -> Need {
        let Some(platform) = self.canonical_platform(ctx) else {
            return Need::No { verifying: true };
        };
        let poll = || -> Result<Need> {
            let repository = &ctx.config.repository;
            let master = ctx.git.tip(&repository.master)?;
            let staging = ctx.git.tip(&repository.staging)?;
            if !ctx.git.is_ancestor(&master, &staging)? {
                return Ok(Need::Yes(Yielded {
                    to: staging,
                    why: TrainNeed::Diverged,
                }));
            }
            let history = if master == staging {
                Vec::new()
            } else {
                self.work.candidate_history(ctx, &master, &staging)?
            };
            let (reply, response) = send(
                ctx,
                Action::Poll {
                    platform,
                    master,
                    staging,
                    history,
                    remote: remote(ctx)?,
                },
            )?;
            let Some(record) = &response.status.active else {
                return Ok(Need::No { verifying: false });
            };
            let recheck = record.owes_recheck(platform);
            let offered = response.recovery.as_ref().or(recheck.as_ref());
            let why = if offered.is_some_and(&recovery) {
                TrainNeed::Recovery
            } else if record.phase == Phase::Preparing {
                TrainNeed::Cut
            } else if self.verification_wanted(ctx, &reply, &response, true) {
                TrainNeed::Verification
            } else {
                return Ok(Need::No {
                    verifying: record.phase == Phase::Verifying,
                });
            };
            Ok(Need::Yes(Yielded {
                to: record.pin.head.clone(),
                why,
            }))
        };
        poll().unwrap_or_else(|error| {
            eprintln!("ignite: could not ask the hub whether a train needs this machine: {error}");
            Need::No { verifying: false }
        })
    }

    /// Runs `list`, and stops its commands once a train needs this machine (see
    /// [`TipVerifier::train_waiting_for`]), which it asks every [`TRAIN_POLL`] and at each
    /// scheduled train boundary, or once a landing's replay waits for a landing tree on this
    /// machine. Returns [`ListYield`] when it yielded. An error means that someone else stopped
    /// the round.
    pub(super) fn list_unless_needed<T>(
        &self,
        ctx: &Context,
        canonical: bool,
        helps: bool,
        list: impl FnOnce() -> T,
    ) -> Result<std::result::Result<T, ListYield>> {
        if self.work.replay_waits() {
            return Ok(Err(ListYield::Replay));
        }
        let activity = crate::steps::current();
        let done = AtomicBool::new(false);
        let own_stopped = AtomicBool::new(false);
        let yielded: Mutex<Option<ListYield>> = Mutex::new(None);
        let nap = self.renew_every.min(Duration::from_millis(100));
        // Made before the listing starts. Made by the watcher's thread, it did not see a train
        // boundary that passed before that thread first ran.
        let mut schedule = TrainPollSchedule::new(ctx, canonical, TRAIN_POLL);
        let result = thread::scope(|scope| {
            let (done, own_stopped) = (&done, &own_stopped);
            let (yielded, activity) = (&yielded, &activity);
            let watcher = scope.spawn(move || {
                let mut last_replay = Instant::now();
                while !done.load(Ordering::SeqCst) {
                    // Unparked when the listing ends, so a short listing does not wait here.
                    thread::park_timeout(nap);
                    if done.load(Ordering::SeqCst) {
                        continue;
                    }
                    let reason = if last_replay.elapsed() >= REPLAY_POLL {
                        last_replay = Instant::now();
                        self.work.replay_waits().then_some(ListYield::Replay)
                    } else {
                        None
                    }
                    .or_else(|| {
                        schedule
                            .due(ctx.clock.now())
                            .then(|| self.train_waiting_for(ctx, helps).map(ListYield::Train))
                            .flatten()
                    });
                    if let Some(reason) = reason {
                        *yielded.lock().unwrap_or_else(PoisonError::into_inner) = Some(reason);
                        if let Some(activity) = activity.as_ref()
                            && activity.stop_itself()
                        {
                            own_stopped.store(true, Ordering::SeqCst);
                        }
                        break;
                    }
                }
            });
            // A panic must end the watcher too, or the scope would wait for it forever.
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(list));
            done.store(true, Ordering::SeqCst);
            watcher.thread().unpark();
            let _ = watcher.join();
            result.unwrap_or_else(|panic| std::panic::resume_unwind(panic))
        });
        if own_stopped.load(Ordering::SeqCst)
            && let Some(activity) = activity.as_ref()
        {
            activity.withdraw_own_stop();
        }
        require_running()?;
        let reason = yielded.into_inner().unwrap_or_else(PoisonError::into_inner);
        Ok(reason.map_or(Ok(result), Err))
    }

    pub(super) fn take_yielded(&self) -> Option<Yielded> {
        self.yielded
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }

    /// Records in the round's budget why the sweep of `master` yielded, when `outcome` says that
    /// a train ended it.
    pub(super) fn note_yield(
        &self,
        master: &Commit,
        tally: &mut meter::Tally,
        outcome: &Result<TipOutcome>,
    ) {
        let Some(yielded) = self.take_yielded() else {
            return;
        };
        if !matches!(outcome, Ok(TipOutcome::Superseded { by }) if *by == yielded.to) {
            return;
        }
        let budget = tally.budget.get_or_insert_default();
        budget.yielded = Some(yielded);
        eprintln!(
            "ignite: the deferred checks at {master} {}",
            budget.summary()
        );
    }
}
