//! Settling a landing's retirement of a deleted check with tip verification's listing.
//!
//! `ignite land --retire-check` retires a regression when the landing gate's listing of the
//! candidate leaves the check out. On 2026-12-12 a gate's listing of the interface checks left
//! out 21 phone-window checks that tip verification's listing of the same commits still had.
//! The hub switched them back on, and tips `0116dbbe9` and `47ca88ade` failed on them again,
//! each costing a failed macOS round of 40 to 80 minutes.
//!
//! So the landing leaves such a check switched off, and the first verified tip seen after the
//! landing, which contains it, settles the retirement with its own listing. Tip verification
//! reports each of these checks either as absent from its family's listing
//! (`regression_absences`) or as still listed (`regression_listed`). An absent check is
//! switched on, so that a later deliberate reintroduction runs. A listed check was never
//! deleted: its regression is filed again, which reopens it on its ticket, and the check stays
//! off until someone fixes it. A check the tip reports neither way, because its family was
//! deferred or its listing failed, waits for a later tip.

use rusqlite::{Connection, OptionalExtension, params};

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::hub::{CheckState, RegressionReport, TipState, TipVerified};
use ignite_core::time::Timestamp;
use ignite_store::hub::check_state::{self, Switch};
use ignite_store::hub::retirements::{self, Unconfirmed};
use ignite_store::{Result, StoreError};

use super::super::filing::UPKEEP;

/// The note on the record of a check switched on once a verified tip confirmed its deletion.
pub const CONFIRMED: &str = "deletion confirmed by a verified tip's listing";

/// What a verified tip settled among the landings' unconfirmed retirements.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Confirmed {
    /// Checks the tip's listing left out, now switched on.
    pub absent: Vec<String>,
    /// Checks the tip's listing still names, whose regressions were filed again.
    pub listed: Vec<String>,
}

/// Settles each landing's unconfirmed retirement that `verified`, a verified tip seen after the
/// landing, reports on (see the module's header). A fallback round at an earlier landing
/// (`failed_descendant`) settles nothing, because that commit may not contain the landing.
pub fn confirm_by_tip(
    conn: &mut Connection,
    verified: &TipVerified,
    now: Timestamp,
) -> Result<Confirmed> {
    let mut settled = Confirmed::default();
    if verified.state != TipState::Verified || verified.failed_descendant.is_some() {
        return Ok(settled);
    }
    let Some(seen) = tip_seen(conn, &verified.commit)? else {
        return Ok(settled);
    };
    let reports = |list: &Option<Vec<CheckName>>, check: &str| {
        list.as_ref()
            .is_some_and(|names| names.iter().any(|name| name.as_str() == check))
    };
    for pending in retirements::unconfirmed(conn)? {
        // A tip the hub saw before the landing pushed does not contain the landing.
        if seen <= pending.at {
            continue;
        }
        if reports(&verified.regression_listed, &pending.check) {
            reopen(conn, &pending, &verified.commit, now)?;
            settled.listed.push(pending.check);
        } else if reports(&verified.regression_absences, &pending.check) {
            let note = format!("{CONFIRMED} at {}", verified.commit);
            let tx = conn.unchecked_transaction()?;
            retirements::confirm(&tx, &pending.check)?;
            check_state::switch(
                &tx,
                &Switch {
                    check: &pending.check,
                    state: CheckState::On,
                    actor: UPKEEP.actor,
                    machine: UPKEEP.machine,
                    note: &note,
                    ticket: Some(&pending.ticket),
                    at: now,
                },
            )?;
            tx.commit()?;
            settled.absent.push(pending.check);
        }
    }
    for (name, ticket, closed) in retirements::pending_batch(conn)? {
        let listed = reports(&verified.regression_listed, &name);
        if seen > closed && !listed && !reports(&verified.regression_absences, &name) {
            conn.execute(
                "UPDATE deletion_batch SET asked=?3 WHERE check_name=?1 AND ticket=?2",
                params![name, ticket, now.to_string()],
            )?;
        }
        if seen > closed && (listed || reports(&verified.regression_absences, &name)) {
            retirements::settle_batch(conn, &name, &ticket, &verified.commit, listed, now)?;
        }
    }
    Ok(settled)
}

fn tip_seen(conn: &Connection, commit: &Commit) -> Result<Option<Timestamp>> {
    let seen: Option<String> = conn
        .query_row(
            "SELECT seen FROM tips WHERE commit_sha = ?1",
            params![commit.as_str()],
            |row| row.get(0),
        )
        .optional()?;
    seen.map(|at| {
        Timestamp::parse(&at)
            .map_err(|error| StoreError::Invalid(format!("tip seen at {at:?}: {error}")))
    })
    .transpose()
}

/// Files `pending`'s regression again, which reopens it on its ticket and reopens a closed
/// ticket, with a comment saying why.
fn reopen(
    conn: &mut Connection,
    pending: &Unconfirmed,
    tip: &Commit,
    now: Timestamp,
) -> Result<()> {
    let commit = |text: &str| {
        text.parse::<Commit>()
            .map_err(|error| StoreError::Invalid(format!("commit {text:?}: {error}")))
    };
    let report = RegressionReport {
        check: pending
            .check
            .parse()
            .map_err(|error| StoreError::Invalid(format!("check {:?}: {error}", pending.check)))?,
        first_bad: commit(&pending.first_bad)?,
        last_good: commit(&pending.last_good)?,
        caused_by: None,
        output: format!(
            "A landing retired {check} as deleted at {landed}, because its gate's listing left \
             the check out. Verified tip {tip}, which contains that landing, still lists it, so \
             the check was not deleted and its regression is open again. It stays switched off: \
             fix it, or delete it and land with `--retire-check` again.",
            check = pending.check,
            landed = pending.commit,
        ),
        suspects: Vec::new(),
        platform: [Os::Macos, Os::Windows, Os::Linux]
            .into_iter()
            .find(|os| os.as_str() == pending.platform),
        search: None,
        found_by: ignite_core::protocol::hub::FoundBy::default(),
        detected_at: Some(tip.clone()),
    };
    super::file(conn, UPKEEP, &report, now)?;
    Ok(())
}
