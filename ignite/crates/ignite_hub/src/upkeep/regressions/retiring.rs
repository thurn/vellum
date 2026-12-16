//! Explicitly retiring a deleted check's regression (`POST /regressions/retire`).
//!
//! When a check is intentionally deleted, no later run can pass it. Retiring its regression
//! settles the regression separately from passing (`state = 'retired'`), records an audited row
//! in `check_retirements`, clears any stale `'off'` switch so a future deliberate reintroduction
//! still runs, and comments on the regression ticket.
//!
//! Retirement requires positive evidence from a successful authoritative listing at the latest
//! verified tip (for standalone retirement here) or at the candidate tree (for `ignite land
//! --retire-check`). Checks still listed, or omitted only because a listing failed, was
//! incomplete, or was skipped, are refused.

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::hub::CheckState;
use ignite_core::protocol::tickets::{BatchRequest, Operation};
use ignite_core::time::Timestamp;
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::check_state::{self, Switch};
use ignite_store::hub::retirements::{self, Retirement, VerifiedAbsence};
use ignite_store::hub::tips;
use ignite_store::{Result, StoreError};

use crate::upkeep::filing::Author;

/// What a retirement did: the ticket holding the regression, the verified tip that confirmed
/// the check absent, and whether the check was already retired.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Retired {
    pub ticket: TicketId,
    pub commit: Commit,
    pub already_retired: bool,
}

/// What confirmed that a retired check is gone.
#[derive(Clone, Copy, Debug)]
enum Evidence<'a> {
    /// The latest verified tip's authoritative listing leaves the check out.
    VerifiedTip,
    /// A landing's gate listed the check's family at this commit and left the check out. Tip
    /// verification has not yet checked that listing (see `confirm_by_tip`), so the check stays
    /// switched off, as it does when a landing that pushes commits retires it.
    CandidateListing(&'a Commit),
}

/// Explicitly retires `check`'s regression after verifying that the latest verified tip
/// positively confirmed `check` absent from a successful authoritative listing.
pub fn retire_check(
    conn: &mut Connection,
    author: Author,
    check: &CheckName,
    note: &str,
    now: Timestamp,
) -> Result<Retired> {
    retire_with(conn, author, check, note, Evidence::VerifiedTip, now)
}

/// Retires `check`'s regression on a landing's word that its gate's listing at `listed_at` left
/// the check out. A landing with no commit to push has no other way to say so: the landing
/// ticket's worker had nothing to land, because staging already held the change that deleted
/// the check, and the verified tip's listing had not yet confirmed it absent.
pub fn retire_listed(
    conn: &mut Connection,
    author: Author,
    check: &CheckName,
    note: &str,
    listed_at: &Commit,
    now: Timestamp,
) -> Result<Retired> {
    let evidence = Evidence::CandidateListing(listed_at);
    retire_with(conn, author, check, note, evidence, now)
}

fn retire_with(
    conn: &mut Connection,
    author: Author,
    check: &CheckName,
    note: &str,
    evidence: Evidence<'_>,
    now: Timestamp,
) -> Result<Retired> {
    let note = note.trim();
    if note.is_empty() {
        return Err(StoreError::Rejected(
            "retiring a check requires a non-empty note explaining why it was removed".to_owned(),
        ));
    }
    let mut tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let row: Option<(String, String, String)> = tx
        .query_row(
            "SELECT ticket, first_bad, state FROM regressions WHERE check_name = ?1",
            params![check.as_str()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    let Some((ticket_raw, first_bad, state)) = row else {
        return Err(StoreError::Rejected(format!("{check} has no regression")));
    };
    let ticket: TicketId = ticket_raw
        .parse()
        .map_err(|error| StoreError::Invalid(format!("ticket ID {ticket_raw:?}: {error}")))?;
    if state == tips::RETIRED {
        let commit = match retirements::last_commit(&tx, check.as_str())? {
            Some(commit) => commit,
            None => first_bad
                .parse()
                .map_err(|error| StoreError::Invalid(format!("commit {first_bad:?}: {error}")))?,
        };
        return Ok(Retired {
            ticket,
            commit,
            already_retired: true,
        });
    }
    if state == tips::FIXED {
        return Err(StoreError::Rejected(format!(
            "{check}'s regression is already fixed"
        )));
    }
    let (commit, recorded) = match evidence {
        Evidence::VerifiedTip => (
            confirm_verified_absence(&tx, check, &first_bad)?,
            "verified-tip",
        ),
        Evidence::CandidateListing(commit) => (commit.clone(), retirements::CANDIDATE_LISTING),
    };
    tips::regression_retired(&tx, check.as_str())?;
    retirements::record(
        &tx,
        &Retirement {
            check: check.as_str(),
            ticket: ticket.as_str(),
            commit: commit.as_str(),
            actor: author.actor,
            machine: author.machine,
            note,
            evidence: recorded,
            at: now,
        },
    )?;
    let verified = matches!(evidence, Evidence::VerifiedTip);
    if verified && check_state::state(&tx, check.as_str())? == Some(CheckState::Off) {
        let switch_note = format!("retired: {note}");
        let switch = Switch {
            check: check.as_str(),
            state: CheckState::On,
            actor: author.actor,
            machine: author.machine,
            note: &switch_note,
            ticket: Some(ticket.as_str()),
            at: now,
        };
        check_state::switch(&tx, &switch)?;
    }
    comment_retirement(
        &mut tx, &ticket, author, check, &commit, note, evidence, now,
    )?;
    tx.commit()?;
    Ok(Retired {
        ticket,
        commit,
        already_retired: false,
    })
}

#[allow(clippy::too_many_arguments)]
fn comment_retirement(
    tx: &mut rusqlite::Transaction<'_>,
    ticket: &TicketId,
    author: Author,
    check: &CheckName,
    commit: &Commit,
    note: &str,
    evidence: Evidence<'_>,
    now: Timestamp,
) -> Result<()> {
    let remaining = remaining(tx, ticket.as_str())?;
    let left = if remaining.is_empty() {
        "No other failing check is on this ticket.".to_owned()
    } else {
        format!(
            "This ticket is done when its other checks pass: {}.",
            remaining.join(", ")
        )
    };
    let how = match evidence {
        Evidence::VerifiedTip => format!("at verified tip {commit}"),
        Evidence::CandidateListing(_) => format!(
            "at {commit}, whose gate listing left it out. It stays switched off until a \
             verified tip that follows lists its family: a check that tip still lists was not \
             deleted, and its regression reopens on this ticket"
        ),
    };
    let ops = vec![Operation::Comment {
        id: ticket.to_string(),
        text: format!(
            "{actor} retired the deleted check {check} {how} ({note}). {left}",
            actor = author.actor
        ),
    }];
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops,
    };
    match batch::apply_in(tx, &request, author.actor, author.machine, now)? {
        BatchOutcome::Applied(_) => Ok(()),
        BatchOutcome::Conflict(conflict) => Err(StoreError::Rejected(format!(
            "retiring {check} on {ticket} conflicted at operation {}",
            conflict.failed
        ))),
    }
}

fn confirm_verified_absence(
    conn: &Connection,
    check: &CheckName,
    first_bad: &str,
) -> Result<Commit> {
    // Tips can fail for hours on unrelated checks, so waiting for a verified tip can hold a
    // deleted check's regression (and `master`) that long. A landing's own listing is the
    // other accepted evidence, so every refusal names it.
    let landing = format!(
        "; to retire it now, move it onto your ticket with `ignite ticket regression move {check} \
         <ticket>` and land any commit from that ticket with `ignite land --retire-check {check}`, \
         whose gate lists {} itself",
        check.family()
    );
    match retirements::latest_verified_absence(conn, check.as_str(), first_bad)? {
        VerifiedAbsence::Confirmed(commit) => Ok(commit),
        VerifiedAbsence::NoVerifiedTip => Err(StoreError::Rejected(format!(
            "cannot retire {check}: no verified tip has confirmed it absent from a successful \
             authoritative listing of {}{landing}",
            check.family()
        ))),
        VerifiedAbsence::PredatesFailure {
            verified,
            first_bad,
        } => Err(StoreError::Rejected(format!(
            "cannot retire {check}: latest verified tip {verified} predates its failing commit \
             {first_bad}{landing}"
        ))),
        VerifiedAbsence::NotConfirmed(verified) => Err(StoreError::Rejected(format!(
            "cannot retire {check}: latest verified tip {verified} did not confirm it absent from \
             a successful authoritative listing of {} (it is still listed, or the listing failed, \
             was incomplete, or was skipped){landing}",
            check.family()
        ))),
    }
}

/// The checks still on `ticket` whose regression is active (neither fixed nor retired).
fn remaining(conn: &Connection, ticket: &str) -> Result<Vec<String>> {
    let mut select = conn.prepare(
        "SELECT check_name FROM regressions WHERE ticket = ?1 AND state IN (?2, ?3)
         ORDER BY check_name",
    )?;
    let names = select
        .query_map(params![ticket, tips::OPEN, tips::REOPENED], |row| {
            row.get(0)
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(names)
}

#[cfg(test)]
mod tests {
    use ignite_core::ids::{CheckName, Commit, MachineId};
    use ignite_core::protocol::hub::{
        CheckState, FoundBy, RegressionReport, TipState, TipVerified,
    };
    use ignite_core::time::Timestamp;
    use ignite_store::hub::{check_state, checks, open_in_memory, rows, tips};

    use super::*;
    use crate::upkeep::regressions;

    fn author() -> Author<'static> {
        Author {
            actor: "worker-1",
            machine: "m-1",
        }
    }

    fn report(check: &str, first_bad: &str, last_good: &str) -> RegressionReport {
        RegressionReport {
            check: check.parse().unwrap(),
            first_bad: Commit::new(first_bad).unwrap(),
            last_good: Commit::new(last_good).unwrap(),
            suspects: Vec::new(),
            caused_by: None,
            output: "failed".to_owned(),
            platform: None,
            search: None,
            found_by: FoundBy::default(),
            detected_at: None,
        }
    }

    fn verify_tip(conn: &Connection, sha: &str, absences: Option<Vec<&str>>, at: Timestamp) {
        tips::verified(
            conn,
            &TipVerified {
                commit: Commit::new(sha).unwrap(),
                machine: MachineId::new("m-1").unwrap(),
                state: TipState::Verified,
                regression_passes: Some(Vec::new()),
                regression_absences: absences.map(|checks| {
                    checks
                        .into_iter()
                        .map(|c| c.parse::<CheckName>().unwrap())
                        .collect()
                }),
                regression_listed: None,
                failure: None,
                failed_descendant: None,
            },
            at,
        )
        .unwrap();
    }

    fn seed_off_regression(conn: &mut Connection, check: &CheckName, t0: Timestamp) -> String {
        checks::upsert(
            conn,
            &[rows::Check {
                name: check.to_string(),
                family: "client-test".to_owned(),
                kind: "regression".to_owned(),
                state: "off".to_owned(),
                check_group: "group".to_owned(),
            }],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO results (check_name, hash, platform, outcome, machine, record, at, last_lookup)
             VALUES (?1, 'h1', '', 'fail', 'm-1', 1, ?2, ?2)",
            params![check.as_str(), t0.to_string()],
        )
        .unwrap();
        tips::seen(conn, "bad1111", t0.plus_seconds(10.0)).unwrap();
        regressions::file(
            conn,
            author(),
            &report(check.as_str(), "bad1111", "0000000"),
            t0.plus_seconds(20.0),
        )
        .unwrap()
        .0
    }

    #[test]
    fn retirement_requires_verified_tip_absence_and_allows_reintroduction() {
        let mut conn = open_in_memory().unwrap();
        let t0 = Timestamp::EPOCH;
        let t = |secs: f64| t0.plus_seconds(secs);
        let check: CheckName = "client-test:phone_row_counts".parse().unwrap();
        let ticket = seed_off_regression(&mut conn, &check, t0);
        let try_retire = |conn: &mut Connection, secs: f64| {
            retire_check(conn, author(), &check, "deleted obsolete test", t(secs))
        };

        // Refused with no verified tip, an older verified tip, or a tip that did not confirm
        // absence, and each refusal names the landing path that needs no verified tip.
        let refusal = try_retire(&mut conn, 30.0).unwrap_err().to_string();
        assert!(refusal.contains("ignite land --retire-check"), "{refusal}");
        verify_tip(&conn, "0000001", Some(vec![check.as_str()]), t(5.0));
        assert!(try_retire(&mut conn, 31.0).is_err());
        verify_tip(&conn, "2222222", Some(vec![]), t(40.0));
        assert!(try_retire(&mut conn, 41.0).is_err());

        // Succeeds when latest verified tip positively confirms absence.
        verify_tip(&conn, "3333333", Some(vec![check.as_str()]), t(50.0));
        let retired = try_retire(&mut conn, 55.0).unwrap();
        assert_eq!(retired.ticket.as_str(), ticket);
        assert_eq!(retired.commit.as_str(), "3333333");
        assert!(!retired.already_retired);

        // Recorded separately from passing, switch cleared, historical results intact.
        let reg_state = |conn: &Connection| -> String {
            conn.query_row(
                "SELECT state FROM regressions WHERE check_name = ?1",
                params![check.as_str()],
                |row| row.get(0),
            )
            .unwrap()
        };
        assert_eq!(reg_state(&conn), tips::RETIRED);
        assert_eq!(
            check_state::state(&conn, check.as_str()).unwrap(),
            Some(CheckState::On)
        );
        assert!(tips::open_regressions(&conn).unwrap().is_empty());
        let hist: i64 = conn
            .query_row(
                "SELECT count(*) FROM results WHERE check_name = ?1 AND outcome = 'fail'",
                params![check.as_str()],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(hist, 1);

        // Repeat is idempotent.
        assert!(try_retire(&mut conn, 56.0).unwrap().already_retired);

        // Deliberate reintroduction that later fails reopens the regression.
        tips::seen(&conn, "bad4444", t(100.0)).unwrap();
        let (reopened_ticket, _) = regressions::file(
            &mut conn,
            author(),
            &report(check.as_str(), "bad4444", "3333333"),
            t(110.0),
        )
        .unwrap();
        assert_eq!(reopened_ticket, ticket);
        assert_eq!(reg_state(&conn), tips::REOPENED);
        assert_eq!(tips::open_regressions(&conn).unwrap().len(), 1);
    }

    /// A landing with no commit retires a deleted check on its own listing, when no verified tip
    /// has confirmed the deletion yet. The check stays off until one does.
    #[test]
    fn a_landings_listing_retires_a_check_that_stays_off_until_a_tip_confirms_it() {
        let mut conn = open_in_memory().unwrap();
        let t0 = Timestamp::EPOCH;
        let t = |secs: f64| t0.plus_seconds(secs);
        let check: CheckName = "client-test:phone_row_counts".parse().unwrap();
        let ticket = seed_off_regression(&mut conn, &check, t0);
        let listed: Commit = Commit::new("5555555").unwrap();

        // No verified tip exists, so the verified-tip path refuses, as the hub did before.
        assert!(retire_check(&mut conn, author(), &check, "deleted", t(30.0)).is_err());

        let retired =
            retire_listed(&mut conn, author(), &check, "deleted", &listed, t(31.0)).unwrap();
        assert_eq!(retired.ticket.as_str(), ticket);
        assert_eq!(retired.commit, listed);
        assert!(!retired.already_retired);
        assert!(tips::open_regressions(&conn).unwrap().is_empty());
        assert_eq!(
            check_state::state(&conn, check.as_str()).unwrap(),
            Some(CheckState::Off)
        );
        assert_eq!(retirements::unconfirmed(&conn).unwrap().len(), 1);

        // A verified tip seen afterwards, whose listing leaves the check out, switches it on.
        verify_tip(&conn, "6666666", Some(vec![check.as_str()]), t(60.0));
        let tip = TipVerified {
            commit: Commit::new("6666666").unwrap(),
            machine: MachineId::new("m-1").unwrap(),
            state: TipState::Verified,
            regression_passes: Some(Vec::new()),
            regression_absences: Some(vec![check.clone()]),
            regression_listed: None,
            failure: None,
            failed_descendant: None,
        };
        let confirmed = regressions::confirm_by_tip(&mut conn, &tip, t(61.0)).unwrap();
        assert_eq!(confirmed.absent, vec![check.to_string()]);
        assert_eq!(
            check_state::state(&conn, check.as_str()).unwrap(),
            Some(CheckState::On)
        );
    }
}
