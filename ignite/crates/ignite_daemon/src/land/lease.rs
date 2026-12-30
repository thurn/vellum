//! The integration branch's lease while a landing holds it.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::tickets::{LeaseBusy, LeaseOp, LeaseReply};
use ignite_core::time::Timestamp;
use ignite_core::traits::{Clock, Hub, Result};

use super::kept_tree::{Kept, round_holds};
use crate::server::Context;

/// How long the hub keeps the integration branch's lease without a renewal.
pub(crate) const LEASE_TTL_S: u64 = 180;
/// The longest wait between two tries for a lease another holder has.
pub(crate) const BUSY_WAIT_S: f64 = 10.0;

/// How long a landing asks again, with no usable answer from the hub, before it goes on without
/// the lease where it may ([`Hub::lands_without_lease`]). A restart of the hub takes seconds and
/// its slowest waits for its database 20 seconds, so this outlasts both.
pub(super) const UNANSWERED_LIMIT_S: f64 = 180.0;

/// The longest pause between two of those tries. The hub keeps a waiter's place in the queue for
/// 60 seconds after its last try, and a try may itself take 30.
pub(super) const UNANSWERED_PAUSE_S: f64 = 15.0;

/// Asks the hub once for the integration branch's lease for `holder`, with `payload` saying
/// who holds it. Returns the guard, or the hub's answer when another holder has it.
pub(crate) fn try_acquire(
    ctx: &Context,
    holder: &str,
    payload: serde_json::Value,
) -> Result<std::result::Result<HeldLease, LeaseBusy>> {
    ask(ctx, holder, payload, None, false)
}

/// [`try_acquire`] for a landing that has lost `lost` passes. With `queue` the caller joins the
/// hub's queue for the lease when another holder has it. Tip rounds and trains, for which `lost`
/// is `None`, go ahead of every landing, whether they queue ([`acquire_ahead`]) or not.
fn ask(
    ctx: &Context,
    holder: &str,
    payload: serde_json::Value,
    lost: Option<u32>,
    queue: bool,
) -> Result<std::result::Result<HeldLease, LeaseBusy>> {
    ask_for(ctx, &staging_lease(ctx), holder, payload, lost, queue)
}

/// The name of the integration branch's lease.
fn staging_lease(ctx: &Context) -> String {
    // Named by the local branch, `staging` for both `staging` and `refs/ignite/staging`, so the
    // lease keeps its name, which the dashboard looks for, whichever ref the remote uses.
    ignite_core::refname::local_branch(&ctx.config.repository.staging)
}

/// [`ask`] for the lease `name`.
pub(super) fn ask_for(
    ctx: &Context,
    name: &str,
    holder: &str,
    payload: serde_json::Value,
    lost: Option<u32>,
    queue: bool,
) -> Result<std::result::Result<HeldLease, LeaseBusy>> {
    let op = LeaseOp::Acquire {
        holder: holder.to_owned(),
        ttl_s: LEASE_TTL_S,
        payload: Some(payload),
        no_queue: !queue,
        lost,
    };
    Ok(match ctx.hub.lease(name, op)? {
        LeaseReply::Held(_) => Ok(HeldLease::start(
            ctx.hub.clone(),
            name.to_owned(),
            holder.to_owned(),
        )),
        LeaseReply::Busy(busy) => Err(busy),
    })
}

/// Takes the integration branch's lease for a release train's writer, waiting at most `limit_s`
/// seconds while a landing holds it. The hub puts a payload of class `train` ahead of every
/// landing in the queue, so the wait is for the present holder only. `None` when the limit
/// passes.
pub(crate) fn acquire_ahead(
    ctx: &Context,
    holder: &str,
    payload: &serde_json::Value,
    limit_s: f64,
) -> Result<Option<HeldLease>> {
    let began = ctx.clock.now();
    let mut queued = Queued {
        ctx,
        name: staging_lease(ctx),
        holder,
        waiting: false,
    };
    loop {
        match ask(ctx, holder, payload.clone(), None, true)? {
            Ok(held) => {
                queued.waiting = false;
                return Ok(Some(held));
            }
            Err(busy) => {
                queued.waiting = true;
                if ctx.clock.now().seconds_since(began) >= limit_s {
                    return Ok(None);
                }
                let name = &ctx.config.repository.staging;
                let _waiting = crate::steps::waiting(match turn_of(&busy) {
                    Some(whose) => format!("the {name} lease: it is the turn of {whose}"),
                    None => format!("the {name} lease, which a landing holds"),
                });
                let nap = if cfg!(test) {
                    Duration::from_millis(1)
                } else {
                    Duration::from_secs_f64(HEAD_WAIT_S)
                };
                match crate::steps::current() {
                    Some(activity) if activity.wait_stop_requested(nap) => {
                        return Err(ignite_core::traits::Error::Conflict(
                            "the wait for the lease was stopped".to_owned(),
                        ));
                    }
                    Some(_) => {}
                    None => std::thread::sleep(nap),
                }
            }
        }
    }
}

/// How long to wait before asking again for a lease `busy` says another holder has: until it
/// expires, between 1 and [`BUSY_WAIT_S`] seconds.
pub(crate) fn busy_wait(ctx: &Context, busy: &LeaseBusy) -> f64 {
    busy.expires_at.map_or(BUSY_WAIT_S, |at| {
        at.seconds_since(ctx.clock.now()).clamp(1.0, BUSY_WAIT_S)
    })
}

/// How long the landing at the head of the queue waits between two tries. Nobody else may take
/// the lease once it is free, so a long wait would leave it unused.
pub(super) const HEAD_WAIT_S: f64 = 2.0;

/// The landing whose turn `busy` says it is (see `super::turn`): its ticket and the
/// passes it has lost. `None` when the lease is held only for a push.
fn turn_of(busy: &LeaseBusy) -> Option<String> {
    if busy.payload["turn"] != true {
        return None;
    }
    let ticket = busy.payload["ticket"].as_str()?;
    let lost = busy.payload["lost"].as_u64().unwrap_or(0);
    Some(format!("{ticket}, which has lost {lost} passes"))
}

/// How often a held lease is renewed.
const RENEW_EVERY: Duration = Duration::from_secs(60);

/// How often the renewing thread of a lease with a limit reads the clock.
const LIMIT_TICK: Duration = if cfg!(test) {
    Duration::from_millis(1)
} else {
    Duration::from_secs(1)
};

/// What a [`HeldLease`] shares with its renewing thread. The thread and the landing hold the
/// lock while they ask the hub, so that no renewal follows the release at the limit.
#[derive(Default)]
struct Shared {
    stopped: bool,
    /// The clock and the time at which the hold ends, for a lease with a limit.
    limit: Option<(Arc<dyn Clock>, Timestamp)>,
}

impl Shared {
    fn over_limit(&self) -> bool {
        self.limit
            .as_ref()
            .is_some_and(|(clock, until)| clock.now() >= *until)
    }
}

/// The integration branch's lease while this landing holds it. A thread renews it every
/// [`RENEW_EVERY`]; dropping the guard stops the thread and releases the lease.
///
/// A renewal the hub answers as busy means another landing holds the branch now (this one's
/// lease expired, for example while the machine slept). The guard remembers that, and
/// [`HeldLease::still_held`] tells the landing before it pushes without the lease.
///
/// A landing in a cloud session also goes on when the hub gives no usable answer for
/// [`UNANSWERED_LIMIT_S`]. Its guard is then `assumed`: nobody granted the lease, so when the hub
/// says that another landing has it, this one never lost it and goes back to the queue.
pub(crate) struct HeldLease {
    hub: Arc<dyn Hub>,
    name: String,
    holder: String,
    lost: Arc<AtomicBool>,
    /// Whether the hub never granted this lease.
    assumed: bool,
    shared: Arc<(Mutex<Shared>, Condvar)>,
    renewer: Option<JoinHandle<()>>,
    /// The landings whose turn this one waited for before it got the lease.
    waited_for: Vec<String>,
}

/// Renews the lease once.
fn renew(hub: &dyn Hub, name: &str, holder: &str) -> Result<LeaseReply> {
    let op = LeaseOp::Renew {
        holder: holder.to_owned(),
        ttl_s: LEASE_TTL_S,
        payload: None,
        if_revision: None,
    };
    hub.lease(name, op)
}

fn renew_once(hub: &dyn Hub, name: &str, holder: &str, lost: &AtomicBool) -> bool {
    note_renewal(renew(hub, name, holder), name, lost)
}

/// Gives the lease back.
fn release(hub: &dyn Hub, name: &str, holder: &str) -> Result<LeaseReply> {
    let op = LeaseOp::Release {
        holder: holder.to_owned(),
        if_revision: None,
    };
    hub.lease(name, op)
}

/// Reads the hub's answer to a renewal. Returns false, and records the loss, when the hub says
/// another holder has the lease. A hub that cannot be reached proves nothing, so that is
/// reported and the lease is kept.
fn note_renewal(reply: Result<LeaseReply>, name: &str, lost: &AtomicBool) -> bool {
    match reply {
        Ok(LeaseReply::Busy(_)) => {
            eprintln!("ignite: the {name} lease was lost to another holder");
            lost.store(true, Ordering::SeqCst);
            false
        }
        Ok(LeaseReply::Held(_)) => true,
        Err(error) => {
            eprintln!("ignite: the {name} lease was not renewed: {error}");
            !lost.load(Ordering::SeqCst)
        }
    }
}

/// Why a pass on `tip` ended that found `staging` at `now`, after it waited for the turns of the
/// landings `waited_for`.
fn moved_during(tip: &Commit, now: &Commit, waited_for: &[String]) -> String {
    let (tip, now) = (super::short(tip), super::short(now));
    if waited_for.is_empty() {
        return format!("the tip moved from {tip} to {now}");
    }
    let turns = waited_for.join("; then of ");
    format!("the tip moved from {tip} to {now} during the turn of {turns}")
}

impl HeldLease {
    pub(crate) fn start(hub: Arc<dyn Hub>, name: String, holder: String) -> HeldLease {
        let shared = Arc::new((Mutex::new(Shared::default()), Condvar::new()));
        let lost = Arc::new(AtomicBool::new(false));
        let renewer = {
            let (hub, name, holder, shared, lost) = (
                hub.clone(),
                name.clone(),
                holder.clone(),
                shared.clone(),
                lost.clone(),
            );
            std::thread::spawn(move || {
                let (state, wake) = &*shared;
                let mut guard = state.lock().unwrap_or_else(PoisonError::into_inner);
                let mut unrenewed = Duration::ZERO;
                loop {
                    let limited = guard.limit.is_some();
                    let tick = if limited { LIMIT_TICK } else { RENEW_EVERY };
                    let (next, waited) = wake
                        .wait_timeout_while(guard, tick, |s| {
                            !s.stopped && s.limit.is_some() == limited
                        })
                        .unwrap_or_else(PoisonError::into_inner);
                    guard = next;
                    if guard.stopped {
                        return;
                    }
                    if guard.over_limit() {
                        // A release the hub does not answer is tried again on drop, and the
                        // lease expires unrenewed meanwhile.
                        match release(hub.as_ref(), &name, &holder) {
                            Ok(_) => lost.store(true, Ordering::SeqCst),
                            Err(error) => {
                                eprintln!("ignite: the {name} lease was not released: {error}");
                            }
                        }
                        return;
                    }
                    if !waited.timed_out() {
                        continue;
                    }
                    unrenewed += tick;
                    if unrenewed >= RENEW_EVERY {
                        unrenewed = Duration::ZERO;
                        if !renew_once(hub.as_ref(), &name, &holder, &lost) {
                            return;
                        }
                    }
                }
            })
        };
        HeldLease {
            hub,
            name,
            holder,
            lost,
            assumed: false,
            shared,
            renewer: Some(renewer),
            waited_for: Vec::new(),
        }
    }

    /// Ends this hold at `until` by `clock`: the lease is then given back, though the landing
    /// still works, and [`HeldLease::still_held`] is false.
    pub(super) fn end_at(&self, clock: Arc<dyn Clock>, until: Timestamp) {
        let (state, wake) = &*self.shared;
        state.lock().unwrap_or_else(PoisonError::into_inner).limit = Some((clock, until));
        wake.notify_all();
    }

    /// Whether the landing took this lease for granted because the hub gave no usable answer.
    pub(super) fn assumed(&self) -> bool {
        self.assumed
    }

    /// Why a pass ended that found `staging` at `now` instead of `tip` once it had the lease. It
    /// names the landings whose turn this one waited for.
    pub(super) fn tip_moved(&self, tip: &Commit, now: &Commit) -> String {
        moved_during(tip, now, &self.waited_for)
    }

    /// Tells the hub that the landing of `ticket`, which holds this lease and has lost `lost`
    /// passes, keeps it for its turn. False when the lease is no longer this landing's.
    pub(super) fn begins_turn(&mut self, ctx: &Context, ticket: &TicketId, lost: u32) -> bool {
        self.waited_for.clear();
        let op = LeaseOp::Acquire {
            holder: self.holder.clone(),
            ttl_s: LEASE_TTL_S,
            payload: Some(said(ctx, ticket, true)),
            no_queue: true,
            lost: Some(lost),
        };
        note_renewal(self.hub.lease(&self.name, op), &self.name, &self.lost)
            && !self.lost.load(Ordering::SeqCst)
    }

    /// An automatic revert requires a positive answer
    /// from the hub immediately before the push.
    pub(crate) fn confirmed(&self) -> bool {
        let reply = renew(self.hub.as_ref(), &self.name, &self.holder);
        let answered = reply.is_ok();
        note_renewal(reply, &self.name, &self.lost) && answered && !self.lost.load(Ordering::SeqCst)
    }

    /// Whether the lease is still this landing's: asks the hub to renew it now, which also
    /// restarts its time to live for the push that follows.
    pub(crate) fn still_held(&self) -> bool {
        let state = self.shared.0.lock().unwrap_or_else(PoisonError::into_inner);
        !state.over_limit()
            && renew_once(self.hub.as_ref(), &self.name, &self.holder, &self.lost)
            && !self.lost.load(Ordering::SeqCst)
    }
}

impl Drop for HeldLease {
    fn drop(&mut self) {
        let (state, wake) = &*self.shared;
        state.lock().unwrap_or_else(PoisonError::into_inner).stopped = true;
        wake.notify_all();
        if let Some(renewer) = self.renewer.take() {
            let _ = renewer.join();
        }
        // A lease that was lost belongs to someone else now; releasing it would free theirs.
        if self.lost.load(Ordering::SeqCst) {
            return;
        }
        if let Err(error) = release(self.hub.as_ref(), &self.name, &self.holder) {
            eprintln!("ignite: the {} lease was not released: {error}", self.name);
        }
    }
}

/// Takes a landing out of the hub's queue for the lease when it stops waiting without it, so
/// that the lease is not kept for it.
pub(super) struct Queued<'a> {
    pub(super) ctx: &'a Context,
    pub(super) name: String,
    pub(super) holder: &'a str,
    pub(super) waiting: bool,
}

impl Drop for Queued<'_> {
    fn drop(&mut self) {
        if self.waiting {
            let op = LeaseOp::Release {
                holder: self.holder.to_owned(),
                if_revision: None,
            };
            let _ = self.ctx.hub.lease(&self.name, op);
        }
    }
}

/// What a landing asks for the lease for, with the landing tree it keeps meanwhile.
pub(super) enum Want<'a> {
    /// Only its push, which needs no tree. With a [`Pass`] it leaves the queue once the tip moves.
    Push(&'a mut Kept, Option<&'a mut Pass>),
    /// Its turn: it means to hold the lease through its checks (see `super::turn`).
    Turn(&'a mut Kept),
}

/// How often a landing in the queue reads the tip from the remote. In between it reads the one
/// that this checkout last fetched.
const FETCH_TIP_S: f64 = 30.0;

/// A pass that is worth nothing once `staging` has moved from `tip`, because the landing would
/// not keep the lease for its next pass (see `super::turn`).
pub(super) struct Pass {
    tip: Commit,
    fetched: Timestamp,
    /// Why the pass ended, once the tip has moved.
    pub(super) ended: Option<String>,
}

impl Pass {
    pub(super) fn on(tip: &Commit, now: Timestamp) -> Pass {
        Pass {
            tip: tip.clone(),
            fetched: now,
            ended: None,
        }
    }

    /// Whether the tip has moved while the landing waited for the turns of `waited_for`. A tip
    /// that cannot be read has not.
    fn ends(&mut self, ctx: &Context, waited_for: &[String]) -> bool {
        let staging = &ctx.config.repository.staging;
        let now = ctx.clock.now();
        let read = if now.seconds_since(self.fetched) >= FETCH_TIP_S {
            self.fetched = now;
            ctx.git.tip(staging)
        } else {
            ctx.git.known_tip(staging)
        };
        self.ended = read
            .ok()
            .filter(|now| *now != self.tip)
            .map(|now| moved_during(&self.tip, &now, waited_for));
        self.ended.is_some()
    }
}

/// What a landing says of itself when it asks for the lease.
pub(super) fn said(ctx: &Context, ticket: &TicketId, turn: bool) -> serde_json::Value {
    serde_json::json!({ "ticket": ticket, "machine": ctx.machine, "turn": turn })
}

impl super::Landing {
    /// Takes the integration branch's lease for this landing's turn if it is free now. `None`,
    /// without a place in the queue, when another holder has it or a landing that has lost as
    /// many passes waits for it, or when the hub of a cloud session gives no usable answer.
    pub(super) fn acquire_free_turn(
        ctx: &Context,
        holder: &str,
        ticket: &TicketId,
        lost: u32,
    ) -> Result<Option<HeldLease>> {
        let name = &ctx.config.repository.staging;
        crate::steps::step(format!(
            "asking for the {name} lease for this landing's turn, after {lost} lost pass"
        ));
        let payload = said(ctx, ticket, true);
        match ask(ctx, holder, payload, Some(lost), false) {
            Err(error) if ctx.hub.lands_without_lease() => {
                eprintln!(
                    "ignite: no turn, as the hub did not answer for the {name} lease: {error}"
                );
                // The hub may have granted the lease before its answer was lost.
                drop(Queued {
                    ctx,
                    name: staging_lease(ctx),
                    holder,
                    waiting: true,
                });
                Ok(None)
            }
            asked => Ok(asked?.ok()),
        }
    }

    /// Takes the integration branch's lease, waiting while another landing holds it. The hub
    /// gives a free lease to the landings that only push before those that want a turn, and among
    /// each to the one that has lost the most passes; this one has lost `lost`. The hub tells the
    /// landings that wait whether it is held for a turn. A holder that died is waited out: its
    /// lease expires within [`LEASE_TTL_S`] seconds.
    ///
    /// While it waits, the landing may give its tree to another one (see [`Kept::give_way`]).
    /// `None` when it did, wants its turn, and is next: it has left the queue, so that the
    /// landing behind it goes first. While a round on this machine has the lease it stays.
    ///
    /// `None` also when it wants the lease for the push of a [`Pass`] that has ended. Such a
    /// landing once stayed in the queue: on December 25, 2026 three of them waited through 5 or 6
    /// turns of other landings, and only then found that the first turn had moved the tip.
    ///
    /// No usable answer from the hub says nothing about who has the lease. A cloud session's
    /// landing then asks again with a growing pause, and goes on without the lease only after
    /// [`UNANSWERED_LIMIT_S`], so that a hub that is down does not stop it. It once took the first
    /// such answer for a grant: at 4:30:52 PM Pacific on 2026-12-23 nine landings that waited for
    /// the lease left the queue together, found that another landing had it, and threw away
    /// rechecks of 872 to 2,725 seconds.
    pub(super) fn acquire(
        &self,
        ctx: &Context,
        holder: &str,
        ticket: &TicketId,
        lost: u32,
        want: Want<'_>,
    ) -> Result<Option<HeldLease>> {
        let (kept, turn, mut pass) = match want {
            Want::Push(kept, pass) => (kept, false, pass),
            Want::Turn(kept) => (kept, true, None),
        };
        let name = &ctx.config.repository.staging;
        crate::steps::step(if turn {
            format!("taking the {name} lease for this landing's turn, after {lost} lost passes")
        } else {
            format!("taking the {name} lease")
        });
        let mut waited_for: Vec<String> = Vec::new();
        let mut queued = Queued {
            ctx,
            name: staging_lease(ctx),
            holder,
            waiting: false,
        };
        // When the hub's first unusable answer in a row came, and the pause before the next try.
        let mut unanswered: Option<(Timestamp, f64)> = None;
        // The wait for the present holder, held while the landing asks again.
        let mut waiting: Option<(String, crate::steps::Waiting)> = None;
        loop {
            if crate::steps::stop_requested() {
                return Err(ignite_core::traits::Error::Conflict(
                    "the landing was stopped".to_owned(),
                ));
            }
            match ask(ctx, holder, said(ctx, ticket, turn), Some(lost), true) {
                Err(error) if ctx.hub.lands_without_lease() => {
                    waiting = None;
                    let now = ctx.clock.now();
                    let (since, pause) = unanswered.unwrap_or((now, 1.0));
                    if now.seconds_since(since) >= UNANSWERED_LIMIT_S {
                        crate::steps::step(format!(
                            "going on without the {name} lease, as the hub did not answer: {error}"
                        ));
                        queued.waiting = false;
                        let name = ignite_core::refname::local_branch(name);
                        let mut held = HeldLease::start(ctx.hub.clone(), name, holder.to_owned());
                        held.assumed = true;
                        held.waited_for = waited_for;
                        return Ok(Some(held));
                    }
                    unanswered = Some((since, (pause * 2.0).min(UNANSWERED_PAUSE_S)));
                    // The hub may have queued or granted this try before its answer was lost.
                    queued.waiting = true;
                    let _waiting = crate::steps::waiting(format!(
                        "the hub's answer about the {name} lease: {error}"
                    ));
                    (self.pause)(pause);
                }
                Err(error) => return Err(error),
                Ok(Ok(mut held)) => {
                    queued.waiting = false;
                    if turn && kept.gave_up() {
                        return Ok(None);
                    }
                    held.waited_for = waited_for;
                    return Ok(Some(held));
                }
                Ok(Err(busy)) => {
                    unanswered = None;
                    queued.waiting = true;
                    kept.give_way(&busy, &ctx.machine);
                    if pass.as_mut().is_some_and(|p| p.ends(ctx, &waited_for)) {
                        return Ok(None);
                    }
                    let next = busy.position == Some(1) && !round_holds(&busy, &ctx.machine);
                    if turn && kept.gave_up() && next {
                        return Ok(None);
                    }
                    let whose = turn_of(&busy);
                    let what = match &whose {
                        Some(whose) => format!("the {name} lease: it is the turn of {whose}"),
                        None => format!("the {name} lease, which another landing holds"),
                    };
                    if waiting.as_ref().is_none_or(|(known, _)| *known != what) {
                        waiting = None;
                        waiting.get_or_insert_with(|| {
                            let guard = crate::steps::waiting(&what);
                            (what, guard)
                        });
                    }
                    if let Some(whose) = whose
                        && waited_for.last() != Some(&whose)
                    {
                        waited_for.push(whose);
                    }
                    let pause_s = busy_wait(ctx, &busy);
                    (self.pause)(if busy.position == Some(1) {
                        pause_s.min(HEAD_WAIT_S)
                    } else {
                        pause_s
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use ignite_core::protocol::tickets::{Lease, LeaseBusy};
    use ignite_core::traits::Error;

    use super::*;

    fn held() -> LeaseReply {
        LeaseReply::Held(Lease {
            name: "staging".to_owned(),
            holder: "m:T.1".to_owned(),
            machine: String::new(),
            expires_at: Timestamp::EPOCH,
            payload: serde_json::Value::Null,
            waiters: Vec::new(),
        })
    }

    #[test]
    fn a_busy_renewal_marks_the_lease_lost_and_an_outage_does_not() {
        let lost = AtomicBool::new(false);
        assert!(note_renewal(Ok(held()), "staging", &lost));
        assert!(note_renewal(
            Err(Error::Unreachable("down".to_owned())),
            "staging",
            &lost
        ));
        assert!(!lost.load(Ordering::SeqCst));
        let busy = Ok(LeaseReply::Busy(LeaseBusy {
            holder: Some("m:T.2".to_owned()),
            expires_at: None,
            position: None,
            seq: None,
            payload: serde_json::Value::Null,
        }));
        assert!(!note_renewal(busy, "staging", &lost));
        assert!(lost.load(Ordering::SeqCst));
    }
}
