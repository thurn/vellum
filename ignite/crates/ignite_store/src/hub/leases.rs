//! Named, expiring leases with a queue of waiters, ported from the ticket service.
//!
//! - A lease belongs to a holder on a machine until `expires_at`. The holder renews it to keep
//!   it, with a new `ttl_s`, and releases it when done.
//! - An `acquire` of a lease someone else holds joins the queue and answers 409 with the
//!   caller's position, unless it says `no_queue`. A waiter stays in the queue for
//!   [`WAITER_SECONDS`] after its last attempt, so a session that stops retrying drops out.
//! - A landing says how many passes it has lost to other landings, and whether it wants its turn,
//!   in which it holds the lease through its checks. Landings that only push go first, then those
//!   that want a turn, each ordered by that number, most first, then by arrival. A tip round's
//!   or a release train's writer goes ahead of every landing, and the landing of an open staging
//!   adaptation, which release trains wait for, ahead of every other landing ([`rank`]).
//! - A landing that wants a turn also says how long it expects its recheck to take, when it
//!   knows. One that expects at most [`SHORT_TURN_S`] seconds goes ahead of the other landings
//!   that want a turn, whatever they have lost, and behind those that only push. A landing that
//!   short turns have passed [`MAX_PASSED`] times goes ahead of every turn, also of longer ones
//!   that lost more passes, because the order could not be a total one otherwise.
//! - When a lease is free, the head of the queue takes it, or a caller that ranks above the head.
//! - A landing's turn, in which it holds a lease through its checks, ends
//!   [`TURN_LIMIT_S`] + [`TURN_GRACE_S`] seconds after it took the lease, however often it renews
//!   it ([`expiry`]).
//! - A waiter that gives up says so with a release, which takes it out of the queue at once.
//! - How long each landing held a lease, and how many passes it had lost, is kept in
//!   `lease_holds`.
//! - `if_revision` on a renew or release succeeds only if the lease's payload has that
//!   `revision`, so a holder can tell its own state from a newer one.
//! - Every change to a lease or to who is queued takes the next feed position and leaves a
//!   change naming the lease, so a waiter long-polling the feed wakes when it is its turn.

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde_json::{Value, json};

use ignite_core::protocol::leases::{TURN_GRACE_S, TURN_LIMIT_S};
use ignite_core::protocol::tickets::{
    FeedChange, Lease, LeaseBusy, LeaseOp, LeaseReply, LeaseWaiter, Status, TRAIN_ADAPTATION_LABEL,
};
use ignite_core::time::Timestamp;

use crate::hub::{feed, tickets};
use crate::{Result, StoreError};

/// How long a waiter keeps its place in the queue after its last attempt.
pub const WAITER_SECONDS: f64 = 60.0;

/// The longest recheck, in seconds, that a landing may expect for its turn to count as short.
const SHORT_TURN_S: f64 = 30.0;

/// How many short turns may go ahead of a waiting landing before it goes ahead of them.
const MAX_PASSED: u32 = 3;

/// Applies one operation to the lease `name` for a holder on `machine`.
pub fn apply(
    conn: &mut Connection,
    name: &str,
    op: &LeaseOp,
    machine: &str,
    now: Timestamp,
) -> Result<LeaseReply> {
    let transaction = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let reply = update(&transaction, name, op, machine, now)?;
    transaction.commit()?;
    Ok(reply)
}

fn update(
    conn: &Connection,
    name: &str,
    op: &LeaseOp,
    machine: &str,
    now: Timestamp,
) -> Result<LeaseReply> {
    let (holder, ttl_s, payload, if_revision, no_queue) = parts(op);
    let lost = rank(conn, op)?;
    let pushes = only_pushes(op);
    let releasing = matches!(op, LeaseOp::Release { .. });
    check(op)?;

    let current = load(conn, name)?;
    let active = current.as_ref().is_some_and(|c| c.expires_at > now);
    let held = active
        && current
            .as_ref()
            .is_some_and(|c| c.holder == *holder && c.machine == machine);
    let waiters = current
        .as_ref()
        .map_or_default(|c| live_waiters(&c.waiters, now));
    let asking = Caller { holder, machine };
    let caller = |waiter: &LeaseWaiter| asking.is(waiter);
    let recheck_s = payload.and_then(|p| p["recheck_s"].as_f64());

    if !matches!(op, LeaseOp::Acquire { .. }) {
        let revision_differs = if_revision.is_some_and(|expected| {
            current
                .as_ref()
                .is_none_or(|c| c.payload.get("revision").and_then(Value::as_str) != Some(expected))
        });
        if !held || revision_differs {
            if releasing && let Some(current) = &current {
                leave(conn, current, waiters, &asking)?;
            }
            return Ok(LeaseReply::Busy(not_held(current.filter(|_| active))));
        }
    }

    if held && refuses_turn(op, current.as_ref(), &waiters, (lost, recheck_s), &caller) {
        let release = LeaseOp::Release {
            holder: holder.clone(),
            if_revision: None,
        };
        update(conn, name, &release, machine, now)?;
        return Ok(LeaseReply::Busy(not_held(None)));
    }

    if let (LeaseOp::Acquire { .. }, Some(current)) = (op, &current)
        && !held
    {
        let asker = LeaseWaiter {
            holder: holder.clone(),
            machine: Some(machine.to_owned()),
            since: now,
            lost,
            pushes,
            recheck_s,
            passed: 0,
        };
        if let Some(busy) = turn_away(conn, current, &waiters, asker, !no_queue, now)? {
            return Ok(busy);
        }
    }

    // The hold that ends here: released, or expired and now taken over.
    if (releasing || !active)
        && let Some(current) = &current
    {
        record_hold(conn, current, now)?;
    }

    if releasing && waiters.is_empty() {
        conn.execute("DELETE FROM leases WHERE name = ?1", [name])?;
        advance(conn, name)?;
        let current = current.expect("a held lease exists");
        return Ok(LeaseReply::Held(Lease {
            expires_at: now,
            waiters,
            ..current
        }));
    }

    let payload = next_payload(op, payload, current.as_ref(), held, now);
    // An older verifier may have finished its checks just as trains
    // took over. Refuse its final renewal as well as a new acquisition.
    if !releasing && payload["class"] == "tip" && super::candidate_round::train_enabled(conn)? {
        return Err(StoreError::Rejected(
            "only the release train may publish a tip".into(),
        ));
    }
    let mut waiters: Vec<LeaseWaiter> = waiters.into_iter().filter(|w| !caller(w)).collect();
    pass_over(
        op,
        current.as_ref().filter(|_| held),
        (lost, recheck_s),
        &mut waiters,
    );
    let next = Lease {
        name: name.to_owned(),
        holder: holder.clone(),
        machine: machine.to_owned(),
        expires_at: if releasing {
            now
        } else {
            expiry(&payload, ttl_s, now)
        },
        payload,
        waiters,
    };
    save(conn, &next)?;
    advance(conn, name)?;
    Ok(LeaseReply::Held(next))
}

/// Refuses an operation that names no holder, holds for no time or says something that is no
/// object.
fn check(op: &LeaseOp) -> Result<()> {
    let (holder, ttl_s, payload, ..) = parts(op);
    let refused = |why: &str| Err(StoreError::Rejected(why.to_owned()));
    if holder.is_empty() {
        return refused("holder must have a value");
    }
    if !matches!(op, LeaseOp::Release { .. }) && ttl_s == 0 {
        return refused("ttl_s must be positive");
    }
    if payload.is_some_and(|p| !p.is_object()) {
        return refused("payload must be an object");
    }
    Ok(())
}

/// An operation's holder, `ttl_s` (0 for a release), payload, expected revision and
/// `no_queue`.
#[allow(clippy::type_complexity)]
fn parts(op: &LeaseOp) -> (&String, u64, Option<&Value>, Option<&str>, bool) {
    match op {
        LeaseOp::Acquire {
            holder,
            ttl_s,
            payload,
            no_queue,
            ..
        } => (holder, *ttl_s, payload.as_ref(), None, *no_queue),
        LeaseOp::Renew {
            holder,
            ttl_s,
            payload,
            if_revision,
        } => (
            holder,
            *ttl_s,
            payload.as_ref(),
            if_revision.as_deref(),
            false,
        ),
        LeaseOp::Release {
            holder,
            if_revision,
        } => (holder, 0, None, if_revision.as_deref(), false),
    }
}

/// The payload field that holds when the current holder, a landing, took the lease.
const SINCE: &str = "since";

/// The [`rank`] of a staging adaptation's landing. Only a tip round's or a train's is higher.
const ADAPTATION: u32 = u32::MAX - 1;

/// What a caller's place among waiters goes by, higher first: the passes a landing has lost. A
/// tip round's revert and a release train's writer go ahead of every landing, which all wait for
/// them. The landing of a repair's staging adaptation comes next, since no train reaches `master`
/// without it. On December 23, 2026 the adaptation of train 33 waited 45 minutes behind other landings.
fn rank(conn: &Connection, op: &LeaseOp) -> Result<u32> {
    let LeaseOp::Acquire { payload, lost, .. } = op else {
        return Ok(0);
    };
    let text = |key: &str| payload.as_ref().and_then(|p| p[key].as_str());
    if matches!(text("class"), Some("tip" | "train")) {
        return Ok(u32::MAX);
    }
    let adapts = match text("ticket") {
        Some(ticket) => tickets::load(conn, ticket)?.is_some_and(|t| {
            t.status != Status::Closed && t.labels.iter().any(|l| l == TRAIN_ADAPTATION_LABEL)
        }),
        None => false,
    };
    Ok(if adapts {
        ADAPTATION
    } else {
        lost.unwrap_or(0)
    })
}

/// Whether `op` is a landing's that wants the lease for its turn.
fn wants_turn(op: &LeaseOp) -> bool {
    matches!(op, LeaseOp::Acquire { payload: Some(said), lost: Some(_), .. } if said["turn"] == true)
}

/// Whether the holder of a lease taken for a push may not keep it as its turn, as it asks in `op`
/// when it finds the tip moved. It may have gone ahead of landings that wait for theirs, so the
/// lease is freed when one of those has lost more passes than its `lost`, or when one that wants
/// a turn goes ahead of the turn it would be, by [`order`].
fn refuses_turn(
    op: &LeaseOp,
    current: Option<&Lease>,
    waiters: &[LeaseWaiter],
    (lost, recheck_s): (u32, Option<f64>),
    caller: &impl Fn(&LeaseWaiter) -> bool,
) -> bool {
    let turn = order(lost, false, recheck_s, 0);
    let ahead = |w: &LeaseWaiter| {
        if w.pushes {
            w.lost > lost
        } else {
            place(w) > turn
        }
    };
    wants_turn(op)
        && current.is_some_and(|lease| lease.payload["turn"] != true)
        && waiters.iter().any(|w| !caller(w) && ahead(w))
}

/// Whether `op` is a landing's that has passed its checks and wants the lease only to push.
fn only_pushes(op: &LeaseOp) -> bool {
    matches!(op, LeaseOp::Acquire { lost: Some(_), .. }) && !wants_turn(op)
}

/// The order of the queue, greatest first, for a caller of [`rank`] `lost`.
///
/// A landing that only pushes needs the lease for about 2 seconds, and its checks are for the tip
/// as it is: a turn that goes first and lands makes them stale. Of the landings that wait for their
/// turn only the first two may have run checks, and only those a push touches run again. On December 23, 2026 a
/// change of three lines had passed its checks at 8:58 PM Pacific and then waited 31 minutes for
/// the lease, of which 12 turns held it for 1,788 seconds.
///
/// A short turn costs the others little, so it goes ahead of longer ones. On December 30, 2026
/// one landing waited 37 minutes for a turn of 18 seconds, behind turns that compiled for
/// minutes. The third part is [`OVERDUE`] for a landing that short turns have passed too often,
/// [`SHORT`] for a short turn and 0 otherwise. Pushes, trains and adaptations keep their places.
fn order(lost: u32, pushes: bool, recheck_s: Option<f64>, passed: u32) -> (bool, bool, u8, u32) {
    let first = lost >= ADAPTATION;
    let turn = if first || pushes {
        0
    } else if passed >= MAX_PASSED {
        OVERDUE
    } else if recheck_s.is_some_and(|seconds| seconds <= SHORT_TURN_S) {
        SHORT
    } else {
        0
    };
    (first, pushes, turn, lost)
}

const SHORT: u8 = 1;
const OVERDUE: u8 = 2;

/// [`order`] for a waiter.
fn place(waiter: &LeaseWaiter) -> (bool, bool, u8, u32) {
    order(waiter.lost, waiter.pushes, waiter.recheck_s, waiter.passed)
}

/// Puts the head of the queue first. Stable, so waiters of the same order stay as they were,
/// which is in arrival order.
fn sort(waiters: &mut [LeaseWaiter]) {
    waiters.sort_by_key(|w| std::cmp::Reverse(place(w)));
}

/// Notes whom `op` passes when it begins a short turn, unless `held`, the caller's own lease, is
/// a turn already: the waiters that would otherwise have come before it, which want a longer turn
/// and have lost as many passes.
fn pass_over(
    op: &LeaseOp,
    held: Option<&Lease>,
    (lost, recheck_s): (u32, Option<f64>),
    waiters: &mut [LeaseWaiter],
) {
    let turn = held.is_some_and(|lease| lease.payload["turn"] == true);
    if !wants_turn(op) || turn || order(lost, false, recheck_s, 0).2 != SHORT {
        return;
    }
    for waiter in waiters.iter_mut() {
        if !waiter.pushes && place(waiter).2 == 0 && waiter.lost >= lost {
            waiter.passed += 1;
        }
    }
    sort(waiters);
}

/// The answer to a renewal or release by anyone but the holder: who has the lease, if anyone.
fn not_held(current: Option<Lease>) -> LeaseBusy {
    LeaseBusy {
        holder: current.as_ref().map(|c| c.holder.clone()),
        expires_at: current.as_ref().map(|c| c.expires_at),
        position: None,
        seq: None,
        payload: current.map_or_default(|c| c.payload),
    }
}

/// Writes the lease's row.
fn save(conn: &Connection, next: &Lease) -> Result<()> {
    conn.execute(
        "INSERT INTO leases (name, holder, machine, expires_at, payload, waiters) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6) \
         ON CONFLICT(name) DO UPDATE SET holder = excluded.holder, machine = excluded.machine, \
           expires_at = excluded.expires_at, payload = excluded.payload, waiters = excluded.waiters",
        params![
            next.name,
            next.holder,
            next.machine,
            next.expires_at.to_string(),
            next.payload.to_string(),
            json!(next.waiters).to_string()
        ],
    )?;
    Ok(())
}

/// What the lease keeps about its holder after `op`: what the holder says, or said before. For a
/// landing the hub adds when it took the lease and the passes it had lost.
fn next_payload(
    op: &LeaseOp,
    said: Option<&Value>,
    current: Option<&Lease>,
    held: bool,
    now: Timestamp,
) -> Value {
    let kept = current.filter(|_| held).map(|c| &c.payload);
    if matches!(op, LeaseOp::Release { .. }) {
        let mut payload = kept.cloned().unwrap_or_else(|| json!({}));
        // The hold is recorded, so the next holder does not record it again.
        if let Some(fields) = payload.as_object_mut() {
            fields.remove(SINCE);
        }
        return payload;
    }
    let mut payload = said.or(kept).cloned().unwrap_or_else(|| json!({}));
    let since = kept.and_then(|p| p.get(SINCE));
    if let LeaseOp::Acquire {
        lost: Some(lost), ..
    } = op
    {
        payload[SINCE] = since.cloned().unwrap_or_else(|| json!(now));
        payload["lost"] = json!(lost);
    } else if let (Some(since), Some(kept)) = (since, kept) {
        payload[SINCE] = since.clone();
        payload["lost"] = kept["lost"].clone();
    }
    payload
}

/// When a lease with `payload` ends that is taken or renewed `now` for `ttl_s` seconds. A landing
/// limits its own turn, but a cloud session runs the Ignite it started with, which may be older
/// than that limit. On December 23, 2026 the limit of 4 minutes reached `staging` at 7:33 PM
/// Pacific, and four sessions with an older Ignite then held the lease in five turns of 516 to
/// 883 seconds while about 20 landings waited. So the hub ends a turn as well. The
/// holder's next renewal is refused, which an Ignite of any age takes as a lost lease: it
/// rechecks and does not push.
fn expiry(payload: &Value, ttl_s: u64, now: Timestamp) -> Timestamp {
    let asked = now.plus_seconds(ttl_s as f64);
    let since = payload.get(SINCE).and_then(Value::as_str);
    let began = since.filter(|_| payload["turn"] == true);
    match began.and_then(|began| Timestamp::parse(began).ok()) {
        Some(began) => asked.min(began.plus_seconds(TURN_LIMIT_S + TURN_GRACE_S)),
        None => asked,
    }
}

/// Keeps how long a landing held `lease`, which was released `now` or expired before.
fn record_hold(conn: &Connection, lease: &Lease, now: Timestamp) -> Result<()> {
    let Some(since) = lease.payload.get(SINCE).and_then(Value::as_str) else {
        return Ok(());
    };
    let until = if lease.expires_at < now {
        lease.expires_at
    } else {
        now
    };
    conn.execute(
        "INSERT INTO lease_holds (name, holder, machine, ticket, since, until, lost, turn) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            lease.name,
            lease.holder,
            lease.machine,
            lease.payload["ticket"].as_str(),
            since,
            until.to_string(),
            lease.payload["lost"].as_i64().unwrap_or(0),
            lease.payload["turn"].as_bool().unwrap_or(false),
        ],
    )?;
    Ok(())
}

/// Takes `caller` out of the queue for `current`, when it waits there.
fn leave(
    conn: &Connection,
    current: &Lease,
    mut waiters: Vec<LeaseWaiter>,
    caller: &Caller<'_>,
) -> Result<()> {
    let before = waiters.len();
    waiters.retain(|w| !caller.is(w));
    if waiters.len() == before {
        return Ok(());
    }
    conn.execute(
        "UPDATE leases SET waiters = ?1 WHERE name = ?2",
        params![json!(waiters).to_string(), current.name],
    )?;
    advance(conn, &current.name)
}

/// Who is asking for a lease.
struct Caller<'a> {
    holder: &'a str,
    machine: &'a str,
}

impl Caller<'_> {
    fn is(&self, waiter: &LeaseWaiter) -> bool {
        waiter.holder == self.holder
            && waiter.machine.as_deref().unwrap_or(self.machine) == self.machine
    }
}

/// Puts `asker` in its place among `waiters` and answers it busy when `current` is still held,
/// or when another waiter is ahead of it: only the head of the queue takes a free lease. `None`
/// when `asker` may take it. It joins the queue when `queues`.
fn turn_away(
    conn: &Connection,
    current: &Lease,
    waiters: &[LeaseWaiter],
    mut asker: LeaseWaiter,
    queues: bool,
    now: Timestamp,
) -> Result<Option<LeaseReply>> {
    let holder = asker.holder.clone();
    let machine = asker.machine.clone().unwrap_or_default();
    let caller = Caller {
        holder: &holder,
        machine: &machine,
    };
    let index = waiters.iter().position(|w| caller.is(w));
    let joins = index.is_none() || waiters.len() != current.waiters.len();
    let mut queue = waiters.to_vec();
    match index {
        Some(index) => {
            asker.passed = queue[index].passed;
            queue[index] = asker;
        }
        None => queue.push(asker),
    }
    sort(&mut queue);
    if current.expires_at <= now && caller.is(&queue[0]) {
        return Ok(None);
    }
    wait(conn, current, &queue, &caller, queues.then_some(joins), now).map(Some)
}

/// Answers an acquire of a lease someone else holds, or that is free but promised to the head
/// of the queue: busy. `queue` holds the waiters in order with the caller in its place, and is
/// kept unless `joins` is `None`, when the caller does not queue. `joins` says whether who is
/// queued changes, which takes a feed position; a waiter retrying only refreshes its entry.
fn wait(
    conn: &Connection,
    current: &Lease,
    waiters: &[LeaseWaiter],
    caller: &Caller<'_>,
    joins: Option<bool>,
    now: Timestamp,
) -> Result<LeaseReply> {
    let payload = if current.expires_at > now {
        current.payload.clone()
    } else {
        Value::Null
    };
    let Some(membership_changed) = joins else {
        return Ok(LeaseReply::Busy(LeaseBusy {
            holder: Some(current.holder.clone()),
            expires_at: Some(current.expires_at),
            position: None,
            seq: Some(feed::current(conn)?),
            payload,
        }));
    };
    let position = waiters.iter().position(|w| caller.is(w)).unwrap_or(0) + 1;
    if waiters != current.waiters.as_slice() {
        conn.execute(
            "UPDATE leases SET waiters = ?1 WHERE name = ?2",
            params![json!(waiters).to_string(), current.name],
        )?;
    }
    if membership_changed {
        advance(conn, &current.name)?;
    }
    Ok(LeaseReply::Busy(LeaseBusy {
        holder: Some(current.holder.clone()),
        expires_at: Some(current.expires_at),
        position: Some(position as u32),
        seq: Some(feed::current(conn)?),
        payload,
    }))
}

/// Every lease that has not expired or still has someone waiting, sorted by name, with only the
/// waiters still in the queue.
pub fn list(conn: &Connection, now: Timestamp) -> Result<Vec<Lease>> {
    let mut statement = conn.prepare("SELECT name FROM leases ORDER BY name")?;
    let names: Vec<String> = statement
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut leases = Vec::new();
    for name in names {
        if let Some(lease) = load(conn, &name)? {
            let waiters = live_waiters(&lease.waiters, now);
            if lease.expires_at > now || !waiters.is_empty() {
                leases.push(Lease { waiters, ..lease });
            }
        }
    }
    Ok(leases)
}

fn load(conn: &Connection, name: &str) -> Result<Option<Lease>> {
    let row: Option<(String, String, String, String, String, String)> = conn
        .query_row(
            "SELECT name, holder, machine, expires_at, payload, waiters FROM leases WHERE name = ?1",
            [name],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            },
        )
        .optional()?;
    let Some((name, holder, machine, expires_at, payload, waiters)) = row else {
        return Ok(None);
    };
    let invalid = |what: &str, error: &dyn std::fmt::Display| {
        StoreError::Invalid(format!("lease {name:?} {what}: {error}"))
    };
    Ok(Some(Lease {
        expires_at: Timestamp::parse(&expires_at).map_err(|e| invalid("expires_at", &e))?,
        payload: serde_json::from_str(&payload).map_err(|e| invalid("payload", &e))?,
        waiters: serde_json::from_str(&waiters).map_err(|e| invalid("waiters", &e))?,
        name: name.clone(),
        holder,
        machine,
    }))
}

fn live_waiters(waiters: &[LeaseWaiter], now: Timestamp) -> Vec<LeaseWaiter> {
    waiters
        .iter()
        .filter(|w| w.since.plus_seconds(WAITER_SECONDS) > now)
        .cloned()
        .collect()
}

/// Takes the next feed position for a change to the lease `name`.
fn advance(conn: &Connection, name: &str) -> Result<()> {
    let seq = feed::next_seq(conn)?;
    feed::record(
        conn,
        &FeedChange {
            seq,
            kind: "lease".to_owned(),
            ticket: None,
            name: Some(name.to_owned()),
        },
    )
}

#[cfg(test)]
#[path = "leases_tests.rs"]
mod tests;

/// Expire abandoned tip leases without removing the queue of waiting
/// holders. The caller holds the same write transaction as the retry.
pub fn expire_tip(conn: &Connection, commit: &str, now: Timestamp, cutoff: &str) -> Result<usize> {
    let mut stmt = conn.prepare_cached(
        "UPDATE leases SET expires_at=?2 WHERE expires_at>?2
           AND json_extract(payload,'$.commit')=?1 AND json_extract(payload,'$.class')='tip'
           AND NOT EXISTS (SELECT 1 FROM machines m WHERE m.id=leases.machine AND m.last_seen>?3)
         RETURNING name",
    )?;
    let changed = stmt
        .query_map([commit, &now.to_string(), cutoff], |r| {
            r.get::<_, String>(0)
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for name in &changed {
        advance(conn, name)?;
    }
    Ok(changed.len())
}
