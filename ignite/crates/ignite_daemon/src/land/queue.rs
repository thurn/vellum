//! The release queue: landings that change Ignite's own source go one after another.
//!
//! Such a landing is gated on the exact tip, and a commit to Ignite's source that lands during
//! its gate makes the pass worthless, because the next one builds and tests Ignite again. In the
//! 6 hours to 8:45 AM Pacific on December 28, 2026, these landings lost 82 passes to each other,
//! 930 minutes of gate time, and one of them needed nine passes. They already went one at a time
//! in effect: whichever finished first threw away the work of the others.
//!
//! So such a landing holds the hub's lease [`RELEASE_QUEUE`] from its first pass until it lands,
//! is refused or stops, and the others wait before a pass, in the order in which they asked. The
//! lease is separate from the integration branch's, so no other landing waits for it, and it
//! covers the landings of fleet machines and cloud sessions alike.
//!
//! - A landing that waits holds no lease on the integration branch, no landing tree and no cores.
//! - A turn lasts [`HOLD_LIMIT_S`] at most. The lease is then given back during the pass, which
//!   goes on and may still land. A further pass queues again, behind those already waiting.
//! - The holder renews the lease while it works. One that dies lets it expire, and the next
//!   landing goes on. A holder that lost the lease so, such as a container that was frozen, waits
//!   again before its next pass.
//! - The queue saves work and protects nothing: the lease on the integration branch still decides
//!   who pushes. So a landing goes on without the queue when the hub does not know it, or gives
//!   no usable answer for [`UNANSWERED_LIMIT_S`].
//! - A stacked child's landing of its parent (`super::stack`) does not queue, because it occupies
//!   a landing tree from start to end, which other landings on its machine need.
//! - A landing that may have pushed before it was cut off first finds out whether it did.

use ignite_core::ids::TicketId;
use ignite_core::protocol::leases::RELEASE_QUEUE;
use ignite_core::time::Timestamp;
use ignite_core::traits::{Error, Result};

use super::by_verdict::touches_ignite;
use super::env::TicketTree;
use super::lease::{
    HEAD_WAIT_S, HeldLease, Queued, UNANSWERED_LIMIT_S, UNANSWERED_PAUSE_S, ask_for, busy_wait,
    said,
};
use super::passes::GateHome;
use super::replies::stopped;
use super::timeline::Timeline;
use super::turn::Turns;
use super::{Landing, Stop};
use crate::server::Context;
use crate::steps;
use crate::steps::waited::RELEASE_QUEUE_WAIT;

/// Give short waits time to finish before commenting on a cloud landing's ticket.
const FIRST_UPDATE_S: f64 = 60.0;
/// How long to wait between ticket comments while the landing remains queued.
const UPDATE_INTERVAL_S: f64 = 300.0;
/// The longest a landing holds its turn, counted from the grant across its passes. One landing
/// kept it for 179 minutes through six passes while every other change to Ignite waited.
pub(super) const HOLD_LIMIT_S: f64 = 30.0 * 60.0;

/// A landing's place in the release queue.
pub(super) struct Queue {
    /// Whether the landing changes Ignite's own source, so that it queues at all.
    joins: bool,
    /// The lease, while it is this landing's turn.
    lease: Option<HeldLease>,
}

impl Landing {
    /// The place of the landing of `held`, which has not asked for its turn yet. A stacked parent
    /// is landed `isolated` from its own ticket tree.
    pub(super) fn queue_of(&self, ctx: &Context, held: &TicketTree, isolated: bool) -> Queue {
        let joins = !isolated
            && self.changes_ignite(ctx, held).unwrap_or_else(|error| {
                eprintln!("ignite: not queued, as the change was not read: {error}");
                false
            });
        Queue { joins, lease: None }
    }

    fn changes_ignite(&self, ctx: &Context, held: &TicketTree) -> Result<bool> {
        let own = self.trees.head(&held.path)?;
        let tip = ctx.git.known_tip(&ctx.config.repository.staging)?;
        let base = ctx.git.merge_base(&held.path, &own, &tip)?;
        Ok(touches_ignite(ctx, &ctx.git.changed(&base, &own)?))
    }

    /// Waits before a pass of the landing `who`, its holder name and ticket, until it is its turn
    /// in the release queue. Returns at once while it still is. Before a wait it gives back the
    /// integration branch's lease and its landing tree.
    pub(super) fn wait_in_queue(
        &self,
        ctx: &Context,
        who: (&str, &TicketId),
        queue: &mut Queue,
        turns: &Turns,
        home: &mut GateHome,
        timeline: &mut Timeline,
    ) -> std::result::Result<(), Stop> {
        if !queue.joins || queue.lease.as_ref().is_some_and(HeldLease::still_held) {
            return Ok(());
        }
        queue.lease = None;
        timeline.leaves_queue(ctx.clock.now());
        turns.end();
        let began = ctx.clock.now();
        let mut waited_for = Vec::new();
        let mut next_update_s = FIRST_UPDATE_S;
        queue.lease = self.join_queue(ctx, who, home, &mut waited_for, |step| {
            let seconds = ctx.clock.now().seconds_since(began);
            if seconds >= next_update_s {
                timeline.waiting_in_queue(ctx, seconds, step);
                next_update_s = seconds + UPDATE_INTERVAL_S;
            }
        })?;
        if let Some(lease) = &queue.lease {
            let until = ctx.clock.now().plus_seconds(HOLD_LIMIT_S);
            lease.end_at(ctx.clock.clone(), until);
            timeline.holds_queue_until(until);
        }
        let seconds = ctx.clock.now().seconds_since(began);
        if seconds >= 1.0 || !waited_for.is_empty() {
            timeline.queued(ctx, seconds, &waited_for);
        }
        Ok(())
    }

    /// The lease of the queue once it is this landing's turn, with the tickets it waited for
    /// added to `waited_for`. `None` when the landing goes on without the queue.
    fn join_queue(
        &self,
        ctx: &Context,
        (holder, ticket): (&str, &TicketId),
        home: &mut GateHome,
        waited_for: &mut Vec<String>,
        mut report_wait: impl FnMut(&str),
    ) -> std::result::Result<Option<HeldLease>, Stop> {
        steps::step("asking for this landing's turn in the release queue");
        let mut queued = Queued {
            ctx,
            name: RELEASE_QUEUE.to_owned(),
            holder,
            waiting: false,
        };
        // When the hub's first unusable answer in a row came, and the pause before the next try.
        let mut unanswered: Option<(Timestamp, f64)> = None;
        // The wait for the present holder, held while the landing asks again.
        let mut waiting: Option<(String, steps::Waiting)> = None;
        loop {
            if steps::stop_requested() {
                return Err(stopped());
            }
            // No landing here has lost a pass that counts, so the hub keeps them in the order in
            // which they asked. Given a number, it also records how long each holds the lease.
            let asked = ask_for(
                ctx,
                RELEASE_QUEUE,
                holder,
                said(ctx, ticket, false),
                Some(0),
                true,
            );
            let (what, pause_s) = match asked {
                Ok(Ok(held)) => {
                    queued.waiting = false;
                    return Ok(Some(held));
                }
                Ok(Err(busy)) => {
                    unanswered = None;
                    queued.waiting = true;
                    home.give_back();
                    let whose = busy.payload["ticket"].as_str();
                    if let Some(whose) = whose
                        && waited_for.last().is_none_or(|last| last != whose)
                    {
                        waited_for.push(whose.to_owned());
                    }
                    let whose = whose.unwrap_or("another landing");
                    let pause_s = busy_wait(ctx, &busy);
                    (
                        format!("{RELEASE_QUEUE_WAIT}, in which it is the turn of {whose}"),
                        if busy.position == Some(1) {
                            pause_s.min(HEAD_WAIT_S)
                        } else {
                            pause_s
                        },
                    )
                }
                Err(error) => {
                    let now = ctx.clock.now();
                    let (since, pause_s) = unanswered.unwrap_or((now, 1.0));
                    let gives_up = now.seconds_since(since) >= UNANSWERED_LIMIT_S;
                    if gives_up || !matches!(error, Error::Unreachable(_)) {
                        steps::step(format!("going on without the release queue: {error}"));
                        return Ok(None);
                    }
                    unanswered = Some((since, (pause_s * 2.0).min(UNANSWERED_PAUSE_S)));
                    // The hub may have queued or granted this try before its answer was lost.
                    queued.waiting = true;
                    home.give_back();
                    (
                        format!("{RELEASE_QUEUE_WAIT}, about which the hub does not answer"),
                        pause_s,
                    )
                }
            };
            report_wait(&what);
            if waiting.as_ref().is_none_or(|(known, _)| *known != what) {
                drop(waiting.take());
                let guard = steps::waiting(&what);
                waiting = Some((what, guard));
            }
            (self.pause)(pause_s);
        }
    }
}
