//! Protection of a landing whose ticket keeps losing landings to rebase conflicts.
//!
//! On December 24, 2026 a change that moved about 230 files lost six landings between 10:46 AM
//! and 2:47 PM Pacific, because other tickets landed edits that conflicted with it while its gate
//! ran. A landing's turn (see `super::turn`) did not help: a landing that ends in its first gate
//! has no lost pass to remember, and a long gate gets no turn. It landed only after every other
//! landing had been paused for an hour.
//!
//! So the hub counts the landings of a ticket that a conflict ended
//! ([`Landing::note_conflict`]). The next landing of a ticket that lost
//! [`LOST_LANDINGS`] of them names its commit to the hub ([`Protection`]), after pushing it to a
//! ref of its own so that other machines can read it (a cloud session has the hub push it, see
//! `crate::cloud_protected`). The hub protects a few landings at a time. The landings of one ticket
//! share [`PROTECTED_S`], so one that fails and begins again gets no more time. A protected
//! landing waits only for those that asked before it.
//!
//! Every landing asks for the protected commits just before it takes the lease for its push,
//! and again once it has the lease, and replays each of them onto its own. On a conflict it waits,
//! without the lease, until the protected landing ends
//! ([`Landing::wait_for_protected`]). Its own gate's results stay as they are. The hub names
//! no commit to a landing that never waits, such as a repair of a release train.
//!
//! A landing waits for [`PROTECTED_S`] in all, however many protected landings follow each other,
//! and then pushes whatever is protected. When `staging` has moved while it waited, its pass is
//! lost, so it begins the next one at once. It once queued for the lease first, which took up to
//! 5 turns of other landings, only to find that out.
//!
//! It reads the tip at every poll and does not wait for the protected landing to end first. Until
//! December 26, 2026 it did, and three landings spent 52 minutes between them, from 10:42 PM to
//! 12:33 AM Pacific, waiting with passes that were already lost. Now the next pass begins at once.
//! That pass takes no lease before its own wait is over, because the lease is of no use to a landing
//! that may not push yet ([`Turns::lost_to_protected`]). If a turn is due, it takes it then
//! ([`Turns::deferred`]).
//!
//! Every pass after the first also asks for the protected commits before its checks run, and waits
//! there while one still conflicts ([`Landing::past_protected`]). When `staging` moves during that
//! wait, only the rebase and the comparison are done again. Before that, each new tip cost a whole
//! recheck: from 4:01 to 4:06 AM Pacific on December 26, 2026, one landing ran three of them, 326
//! seconds in all, against a protected landing that had not ended. The first pass still runs its
//! checks beside the protected landing, because their results are often still good when it ends.
//!
//! What a landing learns about the protected commits it keeps for all its passes ([`Seen`]). The wait
//! before the checks and the one before the push once each began with nothing, so a pass with
//! nothing to recheck asked the hub three times in a row and replayed the same protected commit
//! onto the same head twice. An answer is used only for the same head and the same protected
//! commit. The request made with the lease is always sent, so no push relies on an older reply.
//!
//! Protection is a help and never a requirement. When the hub or the remote does not answer, a
//! landing goes on as if nothing was protected.

use std::path::Path;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::client::Reply;
use ignite_core::protocol::hub::{
    LOST_LANDINGS, PROTECTED_S, PROTECTION_TTL_S, ProtectedLanding, ProtectionRequest,
    ProtectionStep,
};
use ignite_core::time::Timestamp;
use ignite_core::traits::{Error, Hub, Rebase, Result};

use super::env::LandTrees;
use super::timeline::Timeline;
use super::turn::Turns;
use super::{Landing, Rebased, Stop, replies, short};
use crate::server::{Context, error_reply};
use crate::steps;

/// How often a protected landing renews its request. The hub forgets it after
/// [`PROTECTION_TTL_S`].
const RENEW_EVERY: Duration = Duration::from_secs(60);

/// How long a waiting landing pauses before it asks again, in seconds.
const POLL_S: f64 = 10.0;

/// Every this many polls, a waiting landing fetches the tip from the remote instead of reading
/// this checkout's last fetch.
const FETCH_EVERY: u32 = 3;

/// What a landing asks the hub while it is protected.
struct Asks {
    hub: Arc<dyn Hub>,
    ticket: TicketId,
    /// When the landing began, which names it at the hub.
    landing: Timestamp,
    /// The commit named to the hub. Locked while a request is sent, so that a renewal never puts
    /// an older commit back.
    commit: Mutex<Option<Commit>>,
}

impl Asks {
    fn send(&self, step: ProtectionStep) {
        let request = ProtectionRequest {
            ticket: self.ticket.clone(),
            step,
        };
        if let Err(error) = self.hub.landing_protection(&request) {
            eprintln!(
                "ignite: the protection of {} was not updated: {error}",
                self.ticket
            );
        }
    }

    fn protect(&self, commit: &Commit) {
        self.send(ProtectionStep::Protect {
            landing: self.landing,
            commit: commit.clone(),
        });
    }

    fn renew(&self) {
        let named = self.commit.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(commit) = named.as_ref() {
            self.protect(commit);
        }
    }
}

/// The thread that renews a protection, which ends when this is dropped.
struct Renewer {
    stop: Arc<(Mutex<bool>, Condvar)>,
    thread: Option<JoinHandle<()>>,
}

impl Renewer {
    fn start(asks: Arc<Asks>) -> Renewer {
        let stop = Arc::new((Mutex::new(false), Condvar::new()));
        let stopped = stop.clone();
        let thread = std::thread::spawn(move || {
            let (stopped, wake) = &*stopped;
            let mut guard = stopped.lock().unwrap_or_else(PoisonError::into_inner);
            loop {
                let (next, _) = wake
                    .wait_timeout_while(guard, RENEW_EVERY, |stopped| !*stopped)
                    .unwrap_or_else(PoisonError::into_inner);
                guard = next;
                if *guard {
                    return;
                }
                asks.renew();
            }
        });
        Renewer {
            stop,
            thread: Some(thread),
        }
    }
}

impl Drop for Renewer {
    fn drop(&mut self) {
        let (stopped, wake) = &*self.stop;
        *stopped.lock().unwrap_or_else(PoisonError::into_inner) = true;
        wake.notify_all();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The protection of one landing, which ends when this is dropped. It does nothing for a ticket
/// that has lost fewer than [`LOST_LANDINGS`] landings to conflicts.
pub(super) struct Protection {
    asks: Option<Arc<Asks>>,
    trees: Arc<dyn LandTrees>,
    renewer: Option<Renewer>,
}

impl Protection {
    /// Names `head`, the landing's commit in the repository at `repo`, as the one that other
    /// landings must not conflict with. Call it whenever a rebase has changed the commit.
    pub(super) fn cover(&mut self, repo: &Path, head: &Commit) {
        let Some(asks) = &self.asks else { return };
        let mut named = asks.commit.lock().unwrap_or_else(PoisonError::into_inner);
        if named.as_ref() == Some(head) {
            return;
        }
        if let Err(error) = self.trees.publish_protected(repo, &asks.ticket, head) {
            eprintln!(
                "ignite: {} of {} is not protected from conflicts: {error}",
                short(head),
                asks.ticket
            );
            return;
        }
        asks.protect(head);
        *named = Some(head.clone());
        drop(named);
        if self.renewer.is_none() {
            self.renewer = Some(Renewer::start(asks.clone()));
        }
    }
}

impl Drop for Protection {
    fn drop(&mut self) {
        // Without a renewer no commit was named.
        let Some(renewer) = self.renewer.take() else {
            return;
        };
        drop(renewer);
        let Some(asks) = &self.asks else { return };
        asks.send(ProtectionStep::End {
            landing: asks.landing,
        });
        if let Err(error) = self.trees.withdraw_protected(&asks.ticket) {
            eprintln!(
                "ignite: the protected commit of {} was not deleted from the remote: {error}",
                asks.ticket
            );
        }
    }
}

/// What a landing knows about the protected landings, over all its passes. It holds for one head:
/// another one, such as the change on a newer tip, forgets it all.
#[derive(Default)]
pub(super) struct Seen {
    head: Option<Commit>,
    /// The protected landings that the hub last named and that were replayed onto `head`, and
    /// whether each conflicts with it.
    replayed: Vec<(ProtectedLanding, bool)>,
    /// When the landing last asked the hub, if the reply named nobody that `head` conflicts with.
    clear_at: Option<Timestamp>,
}

impl Seen {
    /// Forgets what was learned about another head than `head`.
    fn about(&mut self, head: &Commit) {
        if self.head.as_ref() != Some(head) {
            *self = Seen {
                head: Some(head.clone()),
                ..Seen::default()
            };
        }
    }

    /// Whether the hub said less than [`POLL_S`] before `now` that nothing protected conflicts
    /// with `head`. A landing that is about to queue for the lease need not ask again, because it
    /// asks once it has the lease.
    pub(super) fn just_clear(&self, head: &Commit, now: Timestamp) -> bool {
        self.head.as_ref() == Some(head)
            && self
                .clear_at
                .is_some_and(|at| now.seconds_since(at) < POLL_S)
    }
}

/// Why a wait for a protected landing ended with a lost pass.
struct Lost {
    why: String,
    /// Whether the pass had `waited` first, when the protected landing still conflicts with it.
    /// `None` when that landing has ended.
    held_up: Option<bool>,
}

impl Landing {
    /// The protection of the landing of `ticket` that begins now.
    pub(super) fn protection(&self, ctx: &Context, ticket: &TicketId) -> Protection {
        let request = ProtectionRequest {
            ticket: ticket.clone(),
            step: ProtectionStep::Count,
        };
        // A hub that does not answer, or is older than the route, protects nothing.
        let lost = ctx.hub.landing_protection(&request);
        let asks = lost
            .is_ok_and(|reply| reply.lost >= LOST_LANDINGS)
            .then(|| {
                Arc::new(Asks {
                    hub: ctx.hub.clone(),
                    ticket: ticket.clone(),
                    landing: ctx.clock.now(),
                    commit: Mutex::default(),
                })
            });
        Protection {
            asks,
            trees: self.trees.clone(),
            renewer: None,
        }
    }

    /// Tells the hub when `reply` ends a landing because of a rebase conflict.
    pub(super) fn note_conflict(&self, ctx: &Context, reply: &Reply) {
        if !replies::is_conflict(reply) {
            return;
        }
        let ticket =
            steps::ticket().or_else(|| self.held_tree(ctx, false).ok().map(|held| held.ticket));
        let Some(ticket) = ticket else { return };
        let request = ProtectionRequest {
            ticket,
            step: ProtectionStep::Lost,
        };
        if let Err(error) = ctx.hub.landing_protection(&request) {
            eprintln!(
                "ignite: the conflict of {} was not counted: {error}",
                request.ticket
            );
        }
    }

    /// The first protected landing that a push of `head`, of `ticket`, would end with a conflict.
    /// Its commit is replayed onto `head`, as that landing itself would do after the push. `seen`
    /// keeps the answers for the protected commits that were asked about before. The hub is asked
    /// every time, so a landing whose protection ended or expired holds nobody up.
    pub(super) fn conflicts_with_protected(
        ctx: &Context,
        ticket: &TicketId,
        repo: &Path,
        head: &Commit,
        seen: &mut Seen,
    ) -> Result<Option<TicketId>> {
        seen.about(head);
        seen.clear_at = None;
        let asked = ctx.clock.now();
        let request = ProtectionRequest {
            ticket: ticket.clone(),
            step: ProtectionStep::Look,
        };
        let reply = ctx.hub.landing_protection(&request)?;
        // A hub older than `all` names only the first one.
        let others = if reply.all.is_empty() {
            Vec::from_iter(reply.protected)
        } else {
            reply.all
        };
        seen.replayed
            .retain(|(landing, _)| others.contains(landing));
        for other in others {
            let known = seen.replayed.iter().find(|(landing, _)| *landing == other);
            let conflicts = if let Some((_, conflicts)) = known {
                *conflicts
            } else {
                // A commit that cannot be read holds nobody up: its landing may just have ended.
                // The next request tries it again.
                match Self::would_end(ctx, repo, head, &other) {
                    Ok(conflicts) => {
                        seen.replayed.push((other.clone(), conflicts));
                        conflicts
                    }
                    Err(error) => {
                        eprintln!(
                            "ignite: {ticket} was not compared with the protected {}: {error}",
                            other.ticket
                        );
                        false
                    }
                }
            };
            if conflicts {
                return Ok(Some(other.ticket));
            }
        }
        seen.clear_at = Some(asked);
        Ok(None)
    }

    /// Whether the landing `other` would end with a conflict once `head` is pushed.
    fn would_end(
        ctx: &Context,
        repo: &Path,
        head: &Commit,
        other: &ProtectedLanding,
    ) -> Result<bool> {
        ctx.git.fetch_commit(&other.commit)?;
        let replay = ctx.git.replay(repo, &other.commit, head)?;
        Ok(matches!(replay, Rebase::Conflict { .. }))
    }

    /// Rebases a pass that is about to run its checks until no protected landing conflicts with
    /// it, and returns the tip it is then on. `rebased` is the change on `tip`, in the repository
    /// at `repo`, and `rebase` puts it on another tip. The pass is not lost when `staging` moves
    /// meanwhile, because it has run nothing yet. The change is compared again after each rebase,
    /// so an answer about one commit is never used for another. The time counts towards
    /// [`PROTECTED_S`], after which the pass goes on.
    ///
    /// A turn that the pass is due, or that it gave back for the wait, is taken once nothing
    /// conflicts ([`Turns::deferred`]). The tip is read again under that lease, so the checks run
    /// once, on the commit that lands. A landing that gave its landing tree away meanwhile takes
    /// no turn, which would hold the lease for a cold build.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn past_protected(
        &self,
        ctx: &Context,
        (holder, ticket): (&str, &TicketId),
        repo: &Path,
        (mut tip, mut rebased): (Commit, Rebased),
        turns: &mut Turns,
        timeline: &mut Timeline,
        mut rebase: impl FnMut(&Commit) -> std::result::Result<Rebased, Stop>,
    ) -> std::result::Result<(Commit, Rebased), Stop> {
        let io = |error: Error| Box::new(error_reply(&error));
        let before_s = turns.waited_protected_s;
        while rebased.head != rebased.onto {
            let had_turn = turns.has_turn();
            let commit = (repo, &rebased.head, &tip);
            let lost = self.wait_unless_moved(ctx, ticket, commit, turns);
            let lost = lost.map_err(io)?;
            if had_turn && !turns.has_turn() {
                turns.turn_unused();
                timeline.gives_turn_back();
            }
            if lost.is_none() {
                let asks = turns.deferred.take();
                let asks = asks.filter(|_| !turns.kept.was_freed());
                let Some(asks) = asks else { break };
                let taken = self.take_turn(ctx, holder, ticket, turns, timeline, asks, None);
                if !taken.map_err(io)? {
                    break;
                }
            }
            let now = ctx.git.tip(&ctx.config.repository.staging).map_err(io)?;
            if now != tip {
                tip = now;
                Self::refuse_if_policy_changed(ctx)?;
                rebased = rebase(&tip)?;
                // `rebase` goes past `tip` when only a newer one has no conflict.
                tip = rebased.onto.clone();
            }
        }
        if turns.waited_protected_s > before_s {
            turns.checks_begin(ctx.clock.now());
        }
        Ok((tip, rebased))
    }

    /// Waits until no protected landing conflicts with the commit that the landing of `ticket` is
    /// about to push (see [`Landing::wait_unless_moved`]). Returns why the pass is lost when
    /// `staging` has moved. A turn that ends for the wait did not get to push, so it is still due.
    pub(super) fn wait_for_protected(
        &self,
        ctx: &Context,
        ticket: &TicketId,
        commit: (&Path, &Commit, &Commit),
        turns: &mut Turns,
    ) -> Result<Option<String>> {
        let had_turn = turns.has_turn();
        let lost = self.wait_unless_moved(ctx, ticket, commit, turns)?;
        if had_turn && !turns.has_turn() {
            turns.still_due();
        }
        Ok(lost.map(|lost| {
            if let Some(waited) = lost.held_up {
                turns.lost_to_protected(waited);
            }
            lost.why
        }))
    }

    /// Waits until no protected landing conflicts with `head`, the commit in the repository at
    /// `repo` that the landing of `ticket` is about to push onto `tip`. The landing gives back the
    /// lease of its turn first, and its landing tree as soon as another landing wants one: the
    /// protected landing may be that one. It waits no longer than [`PROTECTED_S`] in all, over
    /// every pass. Returns why the pass is lost when `staging` has moved from `tip`, which ends
    /// the wait at once.
    fn wait_unless_moved(
        &self,
        ctx: &Context,
        ticket: &TicketId,
        (repo, head, tip): (&Path, &Commit, &Commit),
        turns: &mut Turns,
    ) -> Result<Option<Lost>> {
        if turns.waited_protected_s >= PROTECTED_S {
            return Ok(None);
        }
        let look = |seen: &mut Seen| Self::conflicts_with_protected(ctx, ticket, repo, head, seen);
        let Ok(Some(mut other)) = look(&mut turns.seen) else {
            return Ok(None);
        };
        turns.end();
        let staging = &ctx.config.repository.staging;
        let moved = |now: Result<Commit>, when: &str, other: &TicketId| {
            let now = now.ok().filter(|now| now != tip)?;
            Some(format!(
                "the tip moved from {} to {} {when} the wait for the protected {other}",
                short(tip),
                short(&now)
            ))
        };
        // The pass may have been lost before the wait.
        if let Some(why) = moved(ctx.git.tip(staging), "before", &other) {
            let held_up = Some(false);
            return Ok(Some(Lost { why, held_up }));
        }
        let began = ctx.clock.now();
        let before_s = turns.waited_protected_s;
        let mut answered = began;
        let mut polls = 0;
        // Held while the landing asks again, so that the whole wait is one interval.
        let mut waiting: Option<(TicketId, steps::Waiting)> = None;
        loop {
            if steps::stop_requested() {
                return Err(Error::Conflict("the landing was stopped".to_owned()));
            }
            turns.kept.free_if_wanted();
            if waiting.as_ref().is_none_or(|(known, _)| *known != other) {
                waiting = None;
                let what = format!(
                    "the protected landing of {other}, which this change conflicts with, to end"
                );
                waiting.get_or_insert_with(|| (other.clone(), steps::waiting(what)));
            }
            (self.pause)(POLL_S);
            polls += 1;
            turns.waited_protected_s = before_s + ctx.clock.now().seconds_since(began);
            if turns.waited_protected_s >= PROTECTED_S {
                steps::step(format!(
                    "going on after {:.0} minutes of waiting for protected landings, though {other} \
                     has not ended",
                    PROTECTED_S / 60.0
                ));
                break;
            }
            match look(&mut turns.seen) {
                Ok(Some(ticket)) => {
                    answered = ctx.clock.now();
                    other = ticket;
                }
                // A hub that is restarting says nothing about the protected landing.
                Err(_) if ctx.clock.now().seconds_since(answered) < PROTECTION_TTL_S => {}
                Ok(None) | Err(_) => break,
            }
            let now = if polls % FETCH_EVERY == 0 {
                ctx.git.tip(staging)
            } else {
                ctx.git.known_tip(staging)
            };
            if let Some(why) = moved(now, "during", &other) {
                let held_up = Some(true);
                return Ok(Some(Lost { why, held_up }));
            }
        }
        let lost = moved(ctx.git.tip(staging), "during", &other);
        Ok(lost.map(|why| Lost { why, held_up: None }))
    }
}
