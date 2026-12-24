//! Gives every switched-off regression check an owner: an open ticket that will repair it,
//! retire it or fix the product it caught.
//!
//! A switched-off check runs in no tip round, so once the ticket that owned it closes, nothing
//! can fail it to file another. Upkeep puts every such check on its family's triage ticket
//! ([`super::triage`]) on its next pass, whoever switched it off.
//!
//! On 2026-12-17, 530 checks were off and none had an owner. This pass used to own only checks
//! that every listing of their family stored since the latest verified tip still named, so that
//! a deleted check would not be filed for repair. That skipped 436 checks whose tests had been
//! renamed (`app_client::` became `app_client_tests::`), which no listing names any more, and 7
//! interface checks named only by the family's full listing, because other trees store a
//! smaller listing of the same family. It also skipped every check a person had switched off
//! with `ignite flaky off`, and did nothing while the landings freeze was in force. A stale name
//! now gets an owner too, marked as one to retire, because only a retirement removes it.
//!
//! A check already has an owner when an open ticket holds it as an active regression, its flaky
//! ticket is open, an open ticket names it in `ignite_checks`, or its retirement is recorded
//! and waits only for a verified tip.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde::Deserialize;

use ignite_core::protocol::hub::CheckState;
use ignite_core::protocol::tickets::{Status, TicketFields, TicketType};
use ignite_core::time::Timestamp;
use ignite_store::Result;
use ignite_store::hub::{check_state, listings, meta, retirements, tickets, tips};

use super::filing::{self, Filed, Filing, UPKEEP};
use super::signature::Signature;
use super::triage::{self, Member};

/// Prefix used by `ignite_daemon`'s chunked listing storage.
const LISTING_PARTS_HEAD: &str = "ignite-listing-parts ";

#[derive(Deserialize)]
struct StoredListing {
    checks: Vec<StoredCheck>,
}

#[derive(Deserialize)]
struct StoredCheck {
    check: String,
}

/// Puts every switched-off regression check that has no owner on its family's triage ticket,
/// returning the tickets this filed.
pub(crate) fn restore(conn: &mut Connection, now: Timestamp) -> Result<Vec<String>> {
    let orphans = unowned(conn)?;
    if orphans.is_empty() {
        return Ok(Vec::new());
    }
    let first_bad = latest_verified_tip(conn)?.unwrap_or_default();
    let mut by_family: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (name, family) in orphans {
        by_family.entry(family).or_default().push(name);
    }
    let mut filed = Vec::new();
    for (family, names) in by_family {
        let listed = listed_names(conn, &family)?;
        let mut tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut members = Vec::new();
        for name in names {
            if !is_unowned(&tx, &name)? {
                continue;
            }
            let stale = listed.as_ref().is_some_and(|names| !names.contains(&name));
            members.push(Member {
                had_regression: has_regression(&tx, &name)?,
                line: describe(&tx, &name, stale)?,
                name,
            });
        }
        if members.is_empty() {
            continue;
        }
        let why = format!(
            "These checks in `{family}` are switched off and no open ticket owned them, so \
             nothing would ever switch them back on or retire them."
        );
        filed.extend(triage::hold(
            &mut tx, &family, &members, &first_bad, &why, now,
        )?);
        tx.commit()?;
    }
    Ok(filed)
}

/// The `meta` key holding when upkeep first saw a switched-off check with no owner, or an empty
/// string when every one had an owner at the last pass.
const UNOWNED_SINCE: &str = "upkeep.unowned_off_since";

/// How long a switched-off check may go without an owner before upkeep files an alert. Restore
/// owns every one on the pass that sees it, so an hour means restoration itself is failing.
pub(crate) const UNOWNED_ALERT_SECONDS: f64 = 3600.0;

/// Files an alert when some switched-off check has had no owner for
/// [`UNOWNED_ALERT_SECONDS`], naming the checks, and returns what it filed.
pub(crate) fn alert_unowned(conn: &mut Connection, now: Timestamp) -> Result<Vec<Filed>> {
    let orphans = unowned(conn)?;
    if orphans.is_empty() {
        meta::set_mark(conn, UNOWNED_SINCE, "")?;
        return Ok(Vec::new());
    }
    let since = meta::mark(conn, UNOWNED_SINCE)?.and_then(|at| Timestamp::parse(&at).ok());
    let Some(since) = since else {
        meta::set_mark(conn, UNOWNED_SINCE, &now.to_string())?;
        return Ok(Vec::new());
    };
    if now.seconds_since(since) < UNOWNED_ALERT_SECONDS {
        return Ok(Vec::new());
    }
    let names: Vec<&str> = orphans
        .iter()
        .map(|(name, _)| name.as_str())
        .take(50)
        .collect();
    let more = orphans.len().saturating_sub(names.len());
    let mut body = format!(
        "{} switched-off checks have had no open owner since {since}. Upkeep puts every such \
         check on its family's triage ticket on each pass, so this pass's restoration is \
         failing: find out why in the hub's upkeep log, fix it, and confirm that \
         `ignite flaky list` reports every switched-off check owned.\n\n{}",
        orphans.len(),
        names
            .iter()
            .map(|name| format!("- `{name}`"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    if more > 0 {
        let _ = write!(body, "\n\nand {more} more.");
    }
    let signature = Signature::of_subject("switched-off checks", UNOWNED_CATEGORY);
    // `since` stays the same while restoration keeps failing, so a ticket a worker closes on a
    // fix that did not work is filed again an alert period after the close.
    let Some(evidence) = filing::lasting_evidence(
        conn,
        &signature.key(),
        &since.to_string(),
        UNOWNED_ALERT_SECONDS,
        now,
    )?
    else {
        return Ok(Vec::new());
    };
    let filing = Filing {
        signature,
        evidence,
        fields: TicketFields {
            title: Some("Switched-off checks have had no owner for an hour".to_owned()),
            body: Some(body),
            priority: Some(1),
            ticket_type: Some(TicketType::Bug),
            labels: Some(vec!["tier:high".to_owned()]),
            ..TicketFields::default()
        },
        deps: Vec::new(),
        released: true,
        person: false,
        any_machine: false,
    };
    Ok(filing::file_if(conn, UPKEEP, &filing, now, |conn| {
        Ok(!unowned(conn)?.is_empty())
    })?
    .into_iter()
    .collect())
}

/// The category of the alert [`alert_unowned`] files.
const UNOWNED_CATEGORY: &str = "unowned-off-checks";

/// Every switched-off regression check with no owner, with its family, by family and name.
pub(crate) fn unowned(conn: &Connection) -> Result<Vec<(String, String)>> {
    let mut select = conn.prepare(&format!(
        "SELECT c.name, c.family FROM checks c
         WHERE c.kind = 'regression' AND c.state = 'off' AND NOT ({OWNED})
         ORDER BY c.family, c.name"
    ))?;
    let rows = select
        .query_map(owned_params(), |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<Vec<(String, String)>>>()?;
    let mut orphans = Vec::new();
    for (name, family) in rows {
        if !has_open_flaky_owner(conn, &name)? {
            orphans.push((name, family));
        }
    }
    Ok(orphans)
}

/// Whether the check named `c.name` has an owner other than an open flaky ticket. Its
/// parameters are [`owned_params`].
const OWNED: &str = "EXISTS (
         SELECT 1 FROM regressions r LEFT JOIN tickets t ON t.id = r.ticket
         WHERE r.check_name = c.name
           AND (r.state = ?3 OR (r.state IN (?1, ?2) AND t.status != 'closed'))
     ) OR EXISTS (
         SELECT 1 FROM check_retirements cr
         WHERE cr.check_name = c.name AND cr.evidence = ?4
     ) OR EXISTS (
         SELECT 1 FROM retired_names rn WHERE rn.original = c.name
     ) OR c.name IN (
         SELECT j.value FROM tickets t, json_each(t.metadata, '$.ignite_checks') j
         WHERE t.status != 'closed' AND j.value IS NOT NULL
     )";

fn owned_params() -> [&'static str; 4] {
    [
        tips::OPEN,
        tips::REOPENED,
        tips::RETIRED,
        retirements::CANDIDATE_LISTING,
    ]
}

/// Whether `check` is switched off and still has no owner, read again in the write
/// transaction.
pub(crate) fn is_unowned(tx: &Transaction<'_>, check: &str) -> Result<bool> {
    if check_state::state(tx, check)? != Some(CheckState::Off) {
        return Ok(false);
    }
    let owned: bool = tx.query_row(
        &format!("SELECT {OWNED} FROM (SELECT ?5 AS name) c"),
        params![
            tips::OPEN,
            tips::REOPENED,
            tips::RETIRED,
            retirements::CANDIDATE_LISTING,
            check
        ],
        |row| row.get(0),
    )?;
    Ok(!owned && !has_open_flaky_owner(tx, check)?)
}

fn has_open_flaky_owner(conn: &Connection, check: &str) -> Result<bool> {
    let Some(ticket) = check_state::flaky_ticket(conn, check)? else {
        return Ok(false);
    };
    Ok(tickets::load(conn, &ticket)?.is_some_and(|t| t.status != Status::Closed))
}

/// Who switched `check` off, when and why, and whether it is a stale name to retire.
pub(crate) fn describe(conn: &Connection, check: &str, stale: bool) -> Result<String> {
    let last: Option<(String, String, String)> = conn
        .query_row(
            "SELECT actor, at, note FROM check_state_changes
             WHERE check_name = ?1 AND state = 'off' ORDER BY id DESC LIMIT 1",
            [check],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    let mut line = match last {
        Some((actor, at, note)) => {
            let day = at.get(..10).unwrap_or(&at);
            let note = note.trim();
            if note.is_empty() {
                format!("switched off by {actor} on {day}.")
            } else {
                format!("switched off by {actor} on {day}: {note}")
            }
        }
        None => "switched off with no recorded switch.".to_owned(),
    };
    if stale {
        line.push_str(" No stored listing of its family names it any more: retire it.");
    }
    Ok(line)
}

/// The latest verified tip, recorded as the first bad commit of a new regression row.
pub(crate) fn latest_verified_tip(conn: &Connection) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT commit_sha FROM tips WHERE state = 'verified'
             ORDER BY seen DESC, commit_sha DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()?)
}

/// Every check that a stored listing of `family` names, on any machine. A check none of them
/// names is a stale name, such as one a rename left behind. `None` when the family has no
/// listing that can be read, so no check can be called stale.
pub(crate) fn listed_names(conn: &Connection, family: &str) -> Result<Option<BTreeSet<String>>> {
    let hashes: Vec<String> = conn
        .prepare("SELECT hash FROM listings WHERE family = ?1")?
        .query_map([family], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut names: Option<BTreeSet<String>> = None;
    for hash in hashes {
        let Some(text) = load_listing_text(conn, family, &hash)? else {
            continue;
        };
        let Ok(parsed) = serde_json::from_str::<StoredListing>(&text) else {
            continue;
        };
        names
            .get_or_insert_with(BTreeSet::new)
            .extend(parsed.checks.into_iter().map(|item| item.check));
    }
    Ok(names)
}

fn load_listing_text(conn: &Connection, family: &str, hash: &str) -> Result<Option<String>> {
    let Some(text) = listings::get(conn, family, hash)? else {
        return Ok(None);
    };
    let Some(count) = text
        .strip_prefix(LISTING_PARTS_HEAD)
        .and_then(|rest| rest.trim().parse::<usize>().ok())
    else {
        return Ok(Some(text));
    };
    let mut whole = String::new();
    for index in 0..count {
        let part_family = format!("{family}#part{index}");
        let Some(part) = listings::get(conn, &part_family, hash)? else {
            return Ok(None);
        };
        whole.push_str(&part);
    }
    Ok(Some(whole))
}

/// Whether `check` has a row in `regressions`, which a hold updates instead of inserting.
pub(crate) fn has_regression(conn: &Connection, check: &str) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM regressions WHERE check_name = ?1)",
        [check],
        |row| row.get(0),
    )?)
}

#[cfg(test)]
#[path = "orphaned_off_tests.rs"]
mod tests;
