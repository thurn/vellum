//! The integration branch's lease while a landing holds it.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::tickets::{LeaseBusy, LeaseOp, LeaseReply};
use ignite_core::traits::{Hub, Result};

use crate::server::Context;

/// How long the hub keeps the integration branch's lease without a renewal.
pub(crate) const LEASE_TTL_S: u64 = 180;
/// The longest wait between two tries for a lease another holder has.
pub(crate) const BUSY_WAIT_S: f64 = 10.0;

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
    // Named by the local branch, `staging` for both `staging` and `refs/ignite/staging`, so the
    // lease keeps its name, which the dashboard looks for, whichever ref the remote uses.
    let name = ignite_core::refname::local_branch(&ctx.config.repository.staging);
    let op = LeaseOp::Acquire {
        holder: holder.to_owned(),
        ttl_s: LEASE_TTL_S,
        payload: Some(payload),
        no_queue: !queue,
        lost,
    };
    Ok(match ctx.hub.lease(&name, op)? {
        LeaseReply::Held(_) => Ok(HeldLease::start(ctx.hub.clone(), name, holder.to_owned())),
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
const HEAD_WAIT_S: f64 = 2.0;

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

/// The integration branch's lease while this landing holds it. A thread renews it every
/// [`RENEW_EVERY`]; dropping the guard stops the thread and releases the lease.
///
/// A renewal the hub answers as busy means another landing holds the branch now (this one's
/// lease expired, for example while the machine slept). The guard remembers that, and
/// [`HeldLease::still_held`] tells the landing before it pushes without the lease.
pub(crate) struct HeldLease {
    hub: Arc<dyn Hub>,
    name: String,
    holder: String,
    lost: Arc<AtomicBool>,
    stop: Arc<(Mutex<bool>, Condvar)>,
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

impl HeldLease {
    pub(crate) fn start(hub: Arc<dyn Hub>, name: String, holder: String) -> HeldLease {
        let stop = Arc::new((Mutex::new(false), Condvar::new()));
        let lost = Arc::new(AtomicBool::new(false));
        let renewer = {
            let (hub, name, holder, stop, lost) = (
                hub.clone(),
                name.clone(),
                holder.clone(),
                stop.clone(),
                lost.clone(),
            );
            std::thread::spawn(move || {
                let (stopped, wake) = &*stop;
                let mut guard = stopped.lock().unwrap_or_else(PoisonError::into_inner);
                loop {
                    let (next, _) = wake
                        .wait_timeout_while(guard, RENEW_EVERY, |stopped| !*stopped)
                        .unwrap_or_else(PoisonError::into_inner);
                    guard = next;
                    if *guard {
                        return;
                    }
                    if !renew_once(hub.as_ref(), &name, &holder, &lost) {
                        return;
                    }
                }
            })
        };
        HeldLease {
            hub,
            name,
            holder,
            lost,
            stop,
            renewer: Some(renewer),
            waited_for: Vec::new(),
        }
    }

    /// Why a pass ended that found `staging` at `now` instead of `tip` once it had the lease. It
    /// names the landings whose turn this one waited for.
    pub(super) fn tip_moved(&self, tip: &Commit, now: &Commit) -> String {
        let (tip, now) = (super::short(tip), super::short(now));
        if self.waited_for.is_empty() {
            return format!("the tip moved from {tip} to {now}");
        }
        let turns = self.waited_for.join("; then of ");
        format!("the tip moved from {tip} to {now} during the turn of {turns}")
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
        renew_once(self.hub.as_ref(), &self.name, &self.holder, &self.lost)
            && !self.lost.load(Ordering::SeqCst)
    }
}

impl Drop for HeldLease {
    fn drop(&mut self) {
        let (stopped, wake) = &*self.stop;
        *stopped.lock().unwrap_or_else(PoisonError::into_inner) = true;
        wake.notify_all();
        if let Some(renewer) = self.renewer.take() {
            let _ = renewer.join();
        }
        // A lease that was lost belongs to someone else now; releasing it would free theirs.
        if self.lost.load(Ordering::SeqCst) {
            return;
        }
        let op = LeaseOp::Release {
            holder: self.holder.clone(),
            if_revision: None,
        };
        if let Err(error) = self.hub.lease(&self.name, op) {
            eprintln!("ignite: the {} lease was not released: {error}", self.name);
        }
    }
}

/// Takes a landing out of the hub's queue for the lease when it stops waiting without it, so
/// that the lease is not kept for it.
struct Queued<'a> {
    ctx: &'a Context,
    holder: &'a str,
    waiting: bool,
}

impl Drop for Queued<'_> {
    fn drop(&mut self) {
        if self.waiting {
            let name = ignite_core::refname::local_branch(&self.ctx.config.repository.staging);
            let op = LeaseOp::Release {
                holder: self.holder.to_owned(),
                if_revision: None,
            };
            let _ = self.ctx.hub.lease(&name, op);
        }
    }
}

/// What a landing says of itself when it asks for the lease.
fn said(ctx: &Context, ticket: &TicketId, turn: bool) -> serde_json::Value {
    serde_json::json!({ "ticket": ticket, "machine": ctx.machine, "turn": turn })
}

impl super::Landing {
    /// Takes the integration branch's lease for this landing's turn if it is free now. `None`,
    /// without a place in the queue, when another holder has it or a landing that has lost as
    /// many passes waits for it.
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
        Ok(ask(ctx, holder, payload, Some(lost), false)?.ok())
    }

    /// Takes the integration branch's lease, waiting while another landing holds it. The hub
    /// gives a free lease to the waiting landing that has lost the most passes; this one has
    /// lost `lost`. With `turn`, the landing means to hold the lease through its checks (see
    /// `super::turn`), which the hub tells the landings that wait. A holder that died is
    /// waited out: its lease expires within [`LEASE_TTL_S`] seconds.
    pub(super) fn acquire(
        &self,
        ctx: &Context,
        holder: &str,
        ticket: &TicketId,
        lost: u32,
        turn: bool,
    ) -> Result<HeldLease> {
        let name = &ctx.config.repository.staging;
        crate::steps::step(if turn {
            format!("taking the {name} lease for this landing's turn, after {lost} lost passes")
        } else {
            format!("taking the {name} lease")
        });
        let mut waited_for: Vec<String> = Vec::new();
        let mut queued = Queued {
            ctx,
            holder,
            waiting: false,
        };
        loop {
            if crate::steps::stop_requested() {
                return Err(ignite_core::traits::Error::Conflict(
                    "the landing was stopped".to_owned(),
                ));
            }
            match ask(ctx, holder, said(ctx, ticket, turn), Some(lost), true)? {
                Ok(mut held) => {
                    queued.waiting = false;
                    held.waited_for = waited_for;
                    return Ok(held);
                }
                Err(busy) => {
                    queued.waiting = true;
                    let whose = turn_of(&busy);
                    let _waiting = crate::steps::waiting(match &whose {
                        Some(whose) => format!("the {name} lease: it is the turn of {whose}"),
                        None => format!("the {name} lease, which another landing holds"),
                    });
                    if let Some(whose) = whose
                        && waited_for.last() != Some(&whose)
                    {
                        waited_for.push(whose);
                    }
                    let wait = busy_wait(ctx, &busy);
                    (self.pause)(if busy.position == Some(1) {
                        wait.min(HEAD_WAIT_S)
                    } else {
                        wait
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use ignite_core::protocol::tickets::{Lease, LeaseBusy};
    use ignite_core::time::Timestamp;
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
