//! A `native-repair` ticket whose fix has landed but not yet reached `master` waits for the
//! sweep, open and attached to its failures, instead of being closed.
//!
//! A scheduled native sweep verifies a pinned `master`, which the release train holds back
//! until it promotes. Two workers once spent about 27 minutes between them proving that a
//! commit already waiting in the train fixed a sweep's failures. Each closed its ticket, and
//! upkeep reopened both within minutes, because nothing recorded the fix the worker had found.
//!
//! The worker records the wait explicitly with `ignite release --hold-until sweep:<commit>`,
//! naming the landed fix. Upkeep never reads a close note for this. The release keeps the
//! ticket open and its failures attached, and defers it for at most [`SWEEP_HOLD_LASTS_S`],
//! so dispatch does not offer it and upkeep files no second ticket. [`check`] then runs on
//! every upkeep pass:
//!
//! - Once the fix is promoted, the sweeps of the ticket's failures are made due at once
//!   (`ignite_store::hub::tip_coverage::native::hasten`), so they verify the new `master`
//!   instead of waiting for their next scheduled run.
//! - A sweep that passes every check closes the ticket as usual (`native::settle_passes`).
//!   Only that accepted pass resolves it; the hold proves nothing by itself.
//! - The hold ends and the ticket is offered again when a sweep still fails one of its checks
//!   at a `master` that contains the fix, when a check the worker had not seen joins the
//!   ticket, when the fix is reverted or no landing holds it any more, or when the hold lapses.
//!
//! Promotion never waits for the sweep: the failures stay in the owning ticket's gate only.

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::tickets::{REVERTED_KEY, Ticket};
use ignite_core::time::Timestamp;
use ignite_store::Result;
use ignite_store::hub::shared_reads;
use ignite_store::hub::tip_coverage::native::{Repair, hasten, repairs};

use super::super::filing::CHECKS_KEY;
use super::native::{LABEL, dedicated};

/// The ticket metadata key that marks a `defer_until` as a wait for a native sweep, holding a
/// [`SweepWait`].
pub const HOLD_SWEEP: &str = "hold_sweep";

/// The longest a wait for a sweep lasts: two days. A train usually promotes within a day, and a
/// daily sweep made due at promotion reports within a few hours, so a wait still unresolved
/// after two days has met an obstacle that the next worker should look at.
pub const SWEEP_HOLD_LASTS_S: f64 = 48.0 * 3600.0;

/// What a ticket waiting for a sweep records.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SweepWait {
    /// The landed commit the worker named as the fix.
    pub fix: Commit,
    /// How many checks the ticket listed when the wait began. A check that joins later is a
    /// failure the worker has not seen.
    pub checks: usize,
    /// Whether the sweeps of the ticket's failures were made due after the fix was promoted.
    #[serde(default)]
    pub hastened: bool,
}

impl SweepWait {
    /// The wait recorded in a ticket's metadata, if any.
    #[must_use]
    pub fn of(ticket: &Ticket) -> Option<Self> {
        serde_json::from_value(ticket.metadata.get(HOLD_SWEEP)?.clone()).ok()
    }

    #[must_use]
    pub fn to_value(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }
}

/// What [`check`] found.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Keep waiting, and record this updated wait if there is one.
    Wait(Option<SweepWait>),
    /// End the hold and offer the ticket again, for this reason.
    Wake(String),
}

/// The wait `ticket` begins on `fix`, or why it is refused.
pub fn begin(
    conn: &Connection,
    ticket: &Ticket,
    fix: &Commit,
) -> std::result::Result<SweepWait, String> {
    let fail = |e: ignite_store::StoreError| e.to_string();
    if !dedicated(ticket) {
        return Err(format!(
            "--hold-until sweep:{fix} is only for a `{LABEL}` ticket; use a ticket ID or a time"
        ));
    }
    let owned = owned(conn, &ticket.id).map_err(fail)?;
    if owned.is_empty() {
        return Err(format!(
            "{} owns no failing native sweep check, so there is nothing to wait for",
            ticket.id
        ));
    }
    let Some(landing) = landing(conn, fix).map_err(fail)? else {
        return Err(format!(
            "--hold-until sweep:{fix}: no landed ticket holds {fix}; land the fix first or \
             name the commit a landing recorded"
        ));
    };
    if landing.reverted {
        return Err(format!(
            "--hold-until sweep:{fix}: {} landed {fix} and was reverted",
            landing.ticket
        ));
    }
    for row in &owned {
        if contains(conn, &landing.commit, &row.target).map_err(fail)? {
            return Err(format!(
                "--hold-until sweep:{fix}: master `{}` already contains it and the sweep still \
                 fails `{}` there",
                row.target, row.failure.key.check
            ));
        }
    }
    Ok(SweepWait {
        fix: landing.commit,
        checks: listed(ticket),
        hastened: false,
    })
}

/// Whether `ticket`'s wait still holds, and what to do once its fix is promoted.
pub fn check(
    conn: &Connection,
    ticket: &Ticket,
    wait: &SweepWait,
    now: Timestamp,
) -> Result<Verdict> {
    let fix = &wait.fix;
    match landing(conn, fix)? {
        None => {
            return Ok(Verdict::Wake(format!(
                "No landed ticket holds {fix} any more, so the wait for the sweep ended."
            )));
        }
        Some(landing) if landing.reverted => {
            return Ok(Verdict::Wake(format!(
                "{} landed {fix} and was reverted, so the wait for the sweep ended.",
                landing.ticket
            )));
        }
        Some(_) => {}
    }
    if listed(ticket) > wait.checks {
        return Ok(Verdict::Wake(format!(
            "The native sweep failed a check this ticket did not list when it began waiting for \
             {fix}, so the wait ended."
        )));
    }
    let owned = owned(conn, &ticket.id)?;
    for row in &owned {
        if contains(conn, fix, &row.target)? {
            return Ok(Verdict::Wake(format!(
                "The native sweep still failed `{}` on {} at master `{}`, which contains {fix}, \
                 so the wait ended.",
                row.failure.key.check,
                row.platform.as_str(),
                row.target
            )));
        }
    }
    if wait.hastened || !promoted(conn, fix)? {
        return Ok(Verdict::Wait(None));
    }
    let mut hastened = true;
    for row in &owned {
        hastened &= hasten(conn, row.failure.key.check.family(), row.platform, now)?;
    }
    Ok(Verdict::Wait(hastened.then(|| SweepWait {
        hastened,
        ..wait.clone()
    })))
}

/// The unpassed sweep failures `ticket` owns.
fn owned(conn: &Connection, ticket: &TicketId) -> Result<Vec<Repair>> {
    Ok(repairs(conn)?
        .into_iter()
        .filter(|r| r.passed.is_none() && r.owner.as_ref() == Some(ticket))
        .collect())
}

fn listed(ticket: &Ticket) -> usize {
    ticket
        .metadata
        .get(CHECKS_KEY)
        .and_then(Value::as_array)
        .map_or(0, Vec::len)
}

/// A commit that a ticket landed.
#[derive(Clone)]
struct Landing {
    ticket: String,
    commit: Commit,
    reverted: bool,
}

/// The latest landing whose commits include `fix`, which may be abbreviated. The landed commits are shared, since
/// every wait asks for one and finding it means reading every landed ticket.
fn landing(conn: &Connection, fix: &Commit) -> Result<Option<Landing>> {
    let landings = shared_reads::kept(conn, "landed commits", landings)?;
    Ok(landings
        .iter()
        .find(|landing| landing.commit.as_str().starts_with(fix.as_str()))
        .cloned())
}

/// Every commit that a ticket landed, the latest landing first.
fn landings(conn: &Connection) -> Result<Vec<Landing>> {
    let rows = conn
        .prepare(
            "SELECT t.id, c.value, json_type(t.metadata, '$.' || ?1) IS NOT NULL
             FROM tickets t, json_each(t.landed, '$.commits') c
             WHERE t.landed_at IS NOT NULL ORDER BY t.landed_at DESC",
        )?
        .query_map([REVERTED_KEY], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, bool>(2)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows
        .into_iter()
        .filter_map(|(ticket, commit, reverted)| {
            Some(Landing {
                ticket,
                commit: commit.parse().ok()?,
                reverted,
            })
        })
        .collect())
}

fn promoted(conn: &Connection, fix: &Commit) -> Result<bool> {
    Ok(conn
        .query_row(
            "SELECT 1 FROM promoted_commits WHERE commit_sha = ?1",
            [fix.as_str()],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

/// Whether `master` contains `fix`: the promotion that first carried the fix is `master`
/// itself or came before it. As in `native::verified_repair`, a `master` that was never
/// promoted is placed by the time tip verification verified it.
fn contains(conn: &Connection, fix: &Commit, master: &Commit) -> Result<bool> {
    Ok(conn
        .query_row(
            "SELECT 1 FROM promoted_commits fix
             LEFT JOIN promoted_commits pin ON pin.commit_sha = ?2
             WHERE fix.commit_sha = ?1
               AND (fix.prefix_sha = ?2 OR fix.promoted_at <=
                    coalesce(pin.promoted_at, (SELECT verified FROM tips WHERE commit_sha = ?2)))",
            params![fix.as_str(), master.as_str()],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}
