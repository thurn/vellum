//! Reports a check that failed at consecutive tips, or in a failed verdict at a tip that a newer
//! tip replaced, without waiting for a round's culprit search (see
//! `ignite_store::hub::tip_streaks` for why rounds can fail to reach one).
//!
//! The report names the range from the last verified tip to the oldest tip of the streak, and
//! says that no search ran. A round that later reaches its search sends its own report, which
//! adds the culprit to the same ticket.

use rusqlite::{Connection, OptionalExtension, params};

use ignite_core::ids::Commit;
use ignite_core::protocol::hub::{
    CheckState, FoundBy, LandingRegression, RegressionReport, TipCheckFailures,
};
use ignite_core::protocol::tickets::LandedWork;
use ignite_core::time::Timestamp;
use ignite_core::tipround::{CulpritSearch, TipCandidateUpdate};
use ignite_store::hub::tip_streaks::{self, Streak};
use ignite_store::hub::{candidate_round, check_state, incidents, tips};
use ignite_store::{Result, StoreError};

use super::super::filing::{Author, UPKEEP};
use super::super::parse_time;
use super::landing;

/// Files a regression for each check that `failures` shows failing at the last
/// [`tip_streaks::STREAK`] tips, unless its regression is already open. `author` is the
/// machine that sent the failures; a report is pinned to the machine that stored the failed
/// result when the cache still holds it.
pub fn file_streaks(
    conn: &mut Connection,
    author: Author,
    failures: &TipCheckFailures,
    now: Timestamp,
) -> Result<()> {
    let streaks = tip_streaks::streaks(conn, &failures.commit)?;
    file_all(conn, author, &failures.commit, streaks, Why::Streak, now)?;
    Ok(())
}

/// Ensures every failing check of the latest finished failed tip has an open regression ticket
/// while `master` is behind it. While the tip's shared candidate round is still pinned, skips
/// checks whose platform has not yet completed the round (its verifier may still be bisecting
/// or reverting it), but files failures for platforms that already finished even while waiting
/// on an offline or slower peer. Skips checks that have been switched off.
pub fn file_latest_failed_tip(conn: &mut Connection, now: Timestamp) -> Result<Vec<String>> {
    if candidate_round::train_enabled(conn)? {
        return Ok(Vec::new());
    }
    let Some(commit) = tips::latest_failed_tip(conn)? else {
        return Ok(Vec::new());
    };
    let pinned_completed = if candidate_round::enabled(conn)? {
        candidate_round::status(conn)?
            .filter(|status| status.pinned.as_ref() == Some(&commit))
            .map(|status| status.completed)
    } else {
        None
    };
    if pinned_completed
        .as_ref()
        .is_some_and(std::collections::BTreeSet::is_empty)
    {
        return Ok(Vec::new());
    }
    let mut failed = Vec::new();
    for streak in tip_streaks::verdict_failures(conn, &commit)? {
        if check_state::state(conn, streak.key.check.as_str())? == Some(CheckState::Off) {
            continue;
        }
        if let Some(completed) = &pinned_completed {
            let platform = match streak.key.platform {
                Some(os) => Some(os),
                None => streak.output.as_ref().and_then(|output| {
                    super::searcher::os_of(conn, output.machine.as_str())
                        .ok()
                        .flatten()
                }),
            };
            if platform.is_some_and(|os| !completed.contains(&os)) {
                continue;
            }
        }
        failed.push(streak);
    }
    file_all(conn, UPKEEP, &commit, failed, Why::FailedTip, now)
}

/// Files a regression for each check of the failed verdict at the candidate that `update`
/// replaced, when a new round replaced it with a newer staging tip
/// ([`TipCandidateUpdate::superseding`]) and the check's regression is not already open.
/// Call it only after the update was applied. A regression that cannot be filed now is filed
/// when the failure recurs at a later tip, so an error is only logged.
///
/// The round that recorded the verdict searches for culprits afterwards, and the tip loop stops
/// it soon after its candidate is replaced, so its search may never report. Waiting for the
/// next tip's verdict to make a streak left `master` held with no ticket for over an hour.
/// A failure that a round only observed, with no verdict, still needs a streak.
pub fn file_replaced_verdict(
    conn: &mut Connection,
    author: Author,
    update: &TipCandidateUpdate,
    now: Timestamp,
) {
    let Some(replaced) = update.expected.as_ref().filter(|expected| {
        update.superseding
            && expected.fallback.is_none()
            && update.replacement.fallback.is_none()
            && expected.commit != update.replacement.commit
    }) else {
        return;
    };
    let filed = tip_streaks::verdict_failures(conn, &replaced.commit)
        .and_then(|failed| file_all(conn, author, &replaced.commit, failed, Why::Replaced, now));
    if let Err(error) = filed {
        eprintln!(
            "ignite-hub: the failed verdict at {}, replaced by a newer tip, was not filed: {error}",
            replaced.commit
        );
    }
}

/// Why no culprit search ran for a report, as its ticket says.
#[derive(Clone, Copy)]
enum Why {
    /// The check failed at [`tip_streaks::STREAK`] or more consecutive tips.
    Streak,
    /// A newer tip replaced a tip whose verdict failed the check.
    Replaced,
    /// The latest finished tip failed the check and no regression ticket owned it.
    FailedTip,
}

/// Files each of `streaks`, which end at `newest`, whose check has no open regression.
fn file_all(
    conn: &mut Connection,
    author: Author,
    newest: &Commit,
    streaks: Vec<Streak>,
    why: Why,
    now: Timestamp,
) -> Result<Vec<String>> {
    if streaks.is_empty() {
        return Ok(Vec::new());
    }
    let tip_seen = tip_seen(conn, newest)?;
    let open = tips::open_regressions(conn)?;
    let mut filed = Vec::new();
    for streak in streaks {
        if open
            .iter()
            .any(|(check, _)| check == streak.key.check.as_str())
        {
            continue;
        }
        if predates_closure(conn, streak.key.check.as_str(), newest, tip_seen)? {
            continue;
        }
        let machine = streak
            .output
            .as_ref()
            .map_or(author.machine, |output| output.machine.as_str())
            .to_owned();
        let report = report(newest, &streak, why);
        // The pool searches the first failing range, whatever lands meanwhile: a round's own
        // search never ran, because each newer tip replaced the round before it got there.
        let baseline = LandingRegression {
            inputs: obstacle_inputs(conn, report.check.as_str())?,
            report,
            input_hash: None,
        };
        match landing::file_handoff(
            conn,
            Author {
                actor: author.actor,
                machine: &machine,
            },
            &baseline,
            now,
        ) {
            Ok(ticket) => {
                if !filed.contains(&ticket) {
                    filed.push(ticket);
                }
            }
            Err(StoreError::Rejected(reason)) => {
                eprintln!(
                    "ignite-hub: failed tip check {} was not filed: {reason}",
                    baseline.report.check
                );
            }
            Err(error) => return Err(error),
        }
    }
    Ok(filed)
}

/// The inputs that the current candidate incident lists for `check`, so that the pooled
/// search probes only landings that changed them. Empty, which makes every landing in the
/// range a suspect, when no incident lists the check.
fn obstacle_inputs(conn: &Connection, check: &str) -> Result<Vec<String>> {
    Ok(incidents::current(conn)?
        .and_then(|issue| {
            issue
                .view
                .obstacles
                .into_iter()
                .find(|obstacle| obstacle.check.as_str() == check)
        })
        .map(|obstacle| obstacle.inputs)
        .unwrap_or_default())
}

pub(super) fn tip_seen(conn: &Connection, commit: &Commit) -> Result<Option<Timestamp>> {
    conn.query_row(
        "SELECT seen FROM tips WHERE commit_sha = ?1",
        params![commit.as_str()],
        |row| row.get::<_, String>(0),
    )
    .optional()?
    .map(|seen| parse_time(&seen))
    .transpose()
}

/// Whether `commit` (first seen at `tip_seen`) predates the closure of `check`'s existing
/// regression ticket. A round verifying an older tip can post its failures after a fix has
/// already closed the ticket; reopening on that older tip would falsely count the fix as failed.
fn predates_closure(
    conn: &Connection,
    check: &str,
    commit: &Commit,
    tip_seen: Option<Timestamp>,
) -> Result<bool> {
    let Some(tip_seen) = tip_seen else {
        return Ok(false);
    };
    let row: Option<(String, Option<String>)> = conn
        .query_row(
            "SELECT t.closed_at, t.landed
             FROM regressions r
             JOIN tickets t ON t.id = r.ticket
             WHERE r.check_name = ?1 AND t.status = 'closed' AND t.closed_at IS NOT NULL",
            params![check],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((closed_at, landed)) = row else {
        return Ok(false);
    };
    if tip_seen >= parse_time(&closed_at)? {
        return Ok(false);
    }
    // If the failing tip is one of the commits that landed as the fix itself, it does not
    // predate the fix even when the hub saw the pushed commit slightly before recording closure.
    if let Some(landed) = landed
        && let Ok(work) = serde_json::from_str::<LandedWork>(&landed)
        && work
            .commits
            .iter()
            .any(|landed_commit| landed_commit == commit)
    {
        return Ok(false);
    }
    Ok(true)
}

fn report(newest: &Commit, streak: &Streak, why: Why) -> RegressionReport {
    let why = match why {
        Why::Streak => format!(
            "the check failed at {} tips in a row, through {newest}, and newer landings \
             replaced each tip before its round could search",
            streak.tips
        ),
        Why::Replaced => format!(
            "the verdict at {newest} failed the check, and a newer tip replaced it before its \
             round reported a search"
        ),
        Why::FailedTip => format!(
            "the verdict at {newest} failed the check, and no regression ticket was filed for it"
        ),
    };
    let output = match &streak.output {
        Some(output) => {
            let saved = format!(
                "The failing run at {newest} saved its output on {} at {}.",
                output.machine, output.path
            );
            match &output.tail {
                Some(tail) => format!("{tail}\n\n{saved}"),
                None => saved,
            }
        }
        None => String::new(),
    };
    RegressionReport {
        check: streak.key.check.clone(),
        first_bad: streak.first_bad.clone(),
        last_good: streak.last_good.clone(),
        caused_by: None,
        output,
        suspects: Vec::new(),
        platform: streak.key.platform,
        search: Some(CulpritSearch::NotRun { why }),
        found_by: FoundBy::TipVerification,
        detected_at: Some(newest.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ignite_core::config::Os;
    use ignite_core::ids::{CheckName, InputHash, MachineId};
    use ignite_core::protocol::hub::{ResultKey, TipState, TipVerified};
    use ignite_core::protocol::tickets::{BatchRequest, Operation, Status};
    use ignite_store::hub::{self, batch, tickets};

    const AUTHOR: Author<'_> = Author {
        actor: "m-1",
        machine: "m-1",
    };

    fn at(seconds: f64) -> Timestamp {
        Timestamp::EPOCH.plus_seconds(seconds)
    }

    fn key(check: &str, hash: char) -> ResultKey {
        ResultKey {
            check: CheckName::new(check).unwrap(),
            hash: InputHash::new(hash.to_string().repeat(64)).unwrap(),
            platform: Some(Os::Macos),
        }
    }

    fn verified_tip(conn: &mut Connection, sha: &str, seconds: f64) {
        tips::seen(conn, sha, at(seconds)).unwrap();
        let verified = TipVerified {
            commit: Commit::new(sha).unwrap(),
            machine: MachineId::new("m-1").unwrap(),
            state: TipState::Verified,
            regression_passes: Some(Vec::new()),
            regression_absences: None,
            regression_listed: None,
            failure: None,
            failed_descendant: None,
        };
        tips::verified(conn, &verified, at(seconds)).unwrap();
    }

    fn fail_tip(
        conn: &mut Connection,
        sha: &str,
        seconds: f64,
        check: &str,
        hash: char,
    ) -> TipCheckFailures {
        tips::seen(conn, sha, at(seconds)).unwrap();
        let failures = TipCheckFailures {
            commit: Commit::new(sha).unwrap(),
            checks: vec![key(check, hash)],
        };
        tips::note_check_failures(conn, &failures).unwrap();
        failures
    }

    fn close_ticket(conn: &mut Connection, id: &str, seconds: f64, landed: Option<LandedWork>) {
        let request = BatchRequest {
            preconditions: Vec::new(),
            ops: vec![Operation::Close {
                id: id.to_owned(),
                reason: "fixed".to_owned(),
                include_ready: false,
            }],
        };
        batch::apply(conn, &request, "worker", "m-1", at(seconds)).unwrap();
        if let Some(work) = landed {
            let json = serde_json::to_string(&work).unwrap();
            conn.execute(
                "UPDATE tickets SET landed = ?1 WHERE id = ?2",
                params![json, id],
            )
            .unwrap();
        }
    }

    #[test]
    fn stale_tip_failure_does_not_reopen_closed_regression() {
        let mut conn = hub::open_in_memory().unwrap();
        verified_tip(&mut conn, "aaaa", 1.0);
        fail_tip(&mut conn, "bbbb", 2.0, "x:a", 'b');
        let tip_c = fail_tip(&mut conn, "cccc", 3.0, "x:a", 'c');
        file_streaks(&mut conn, AUTHOR, &tip_c, at(4.0)).unwrap();

        let ticket_id: String = conn
            .query_row(
                "SELECT ticket FROM regressions WHERE check_name = 'x:a'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        close_ticket(
            &mut conn,
            &ticket_id,
            10.0,
            Some(LandedWork {
                commits: vec![Commit::new("dddd").unwrap()],
                files: vec!["a.rs".to_owned()],
                note: "fix".to_owned(),
                ..LandedWork::default()
            }),
        );

        // Another machine reports the older tip `cccc` (seen at 3.0 < closed_at 10.0) after the fix.
        file_streaks(&mut conn, AUTHOR, &tip_c, at(12.0)).unwrap();
        let loaded = tickets::load(&conn, &ticket_id).unwrap().unwrap();
        assert_eq!(loaded.status, Status::Closed);

        // A failure at a tip seen after closure reopens the regression.
        let tip_e = fail_tip(&mut conn, "eeee", 15.0, "x:a", 'e');
        file_streaks(&mut conn, AUTHOR, &tip_e, at(16.0)).unwrap();
        let loaded = tickets::load(&conn, &ticket_id).unwrap().unwrap();
        assert_eq!(loaded.status, Status::Open);
    }

    #[test]
    fn failure_on_the_landed_fix_commit_reopens_even_if_seen_before_close() {
        let mut conn = hub::open_in_memory().unwrap();
        verified_tip(&mut conn, "aaaa", 1.0);
        fail_tip(&mut conn, "bbbb", 2.0, "x:a", 'b');
        let tip_c = fail_tip(&mut conn, "cccc", 3.0, "x:a", 'c');
        file_streaks(&mut conn, AUTHOR, &tip_c, at(4.0)).unwrap();

        let ticket_id: String = conn
            .query_row(
                "SELECT ticket FROM regressions WHERE check_name = 'x:a'",
                [],
                |r| r.get(0),
            )
            .unwrap();

        // The fix commit `dddd` is seen slightly before closure is recorded.
        let tip_d = fail_tip(&mut conn, "dddd", 9.0, "x:a", 'd');
        close_ticket(
            &mut conn,
            &ticket_id,
            10.0,
            Some(LandedWork {
                commits: vec![Commit::new("dddd").unwrap()],
                files: vec!["a.rs".to_owned()],
                note: "fix".to_owned(),
                ..LandedWork::default()
            }),
        );

        file_streaks(&mut conn, AUTHOR, &tip_d, at(12.0)).unwrap();
        let loaded = tickets::load(&conn, &ticket_id).unwrap().unwrap();
        assert_eq!(loaded.status, Status::Open);
    }

    fn failed_verdict(conn: &mut Connection, sha: &str, seconds: f64, check: &str, hash: char) {
        tips::seen(conn, sha, at(seconds)).unwrap();
        let verified = TipVerified {
            commit: Commit::new(sha).unwrap(),
            machine: MachineId::new("m-1").unwrap(),
            state: TipState::Failed,
            regression_passes: None,
            regression_absences: None,
            regression_listed: None,
            failure: Some(ignite_core::protocol::hub::TipFailure {
                checks: vec![key(check, hash)],
                unverified_commits: Vec::new(),
            }),
            failed_descendant: None,
        };
        tips::verified(conn, &verified, at(seconds)).unwrap();
    }

    #[test]
    fn latest_failed_tip_files_regression_for_single_unowned_failure() {
        let mut conn = hub::open_in_memory().unwrap();
        verified_tip(&mut conn, "aaaa", 1.0);
        failed_verdict(&mut conn, "bbbb", 2.0, "pytest:grant", 'b');

        let filed = file_latest_failed_tip(&mut conn, at(3.0)).unwrap();
        assert_eq!(filed.len(), 1);
        let loaded = tickets::load(&conn, &filed[0]).unwrap().unwrap();
        assert_eq!(loaded.status, Status::Open);

        // Idempotent once the check has an open regression ticket.
        assert!(
            file_latest_failed_tip(&mut conn, at(4.0))
                .unwrap()
                .is_empty()
        );

        // A fix on staging closes its ticket. The old verdict stays visible until
        // verification catches up, without reopening a ticket against that fix.
        close_ticket(
            &mut conn,
            &filed[0],
            4.5,
            Some(LandedWork {
                commits: vec![Commit::new("cccc").unwrap()],
                ..LandedWork::default()
            }),
        );
        tips::seen(&conn, "cccc", at(5.0)).unwrap();
        assert!(
            file_latest_failed_tip(&mut conn, at(5.1))
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            tips::latest_failed_tip(&conn).unwrap(),
            Some(Commit::new("bbbb").unwrap())
        );
        verified_tip(&mut conn, "cccc", 5.5);
        assert_eq!(tips::latest_failed_tip(&conn).unwrap(), None);
        assert!(
            file_latest_failed_tip(&mut conn, at(6.0))
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn latest_failed_tip_files_completed_platform_failures_while_peer_is_still_pinned() {
        use ignite_core::config::Candidate;
        use ignite_core::tipround::shared::{Command, Policy};

        let mut conn = hub::open_in_memory().unwrap();
        let policy = Policy {
            candidate: Candidate {
                enabled: true,
                revert_first: true,
                landings: 1,
                canonical_hosts: [(Os::Macos, "jarvis".into()), (Os::Linux, "cygnus".into())]
                    .into(),
                ..Candidate::default()
            },
            protected: Some(std::collections::BTreeSet::new()),
            ..Policy::default()
        };
        candidate_round::publish(&conn, &policy).unwrap();
        verified_tip(&mut conn, "aaaa", 1.0);

        let bbbb = Commit::new("bbbb").unwrap();
        tips::seen(&conn, "bbbb", at(2.0)).unwrap();
        candidate_round::accept(&conn, &bbbb, at(2.0), false).unwrap();
        candidate_round::apply(
            &mut conn,
            &Command::Poll {
                master: Commit::new("aaaa").unwrap(),
                staging: bbbb.clone(),
                history: vec![bbbb.clone()],
                platform: Os::Macos,
                green: None,
                revert: false,
            },
            at(2.0),
        )
        .unwrap();

        let mac_key = key("client-test:freeze_install", 'a');
        let linux_key = ResultKey {
            check: CheckName::new("oracle:linux_only").unwrap(),
            hash: InputHash::new("b".repeat(64)).unwrap(),
            platform: Some(Os::Linux),
        };
        tips::verified(
            &conn,
            &TipVerified {
                commit: bbbb.clone(),
                machine: MachineId::new("m-1").unwrap(),
                state: TipState::Failed,
                regression_passes: None,
                regression_absences: None,
                regression_listed: None,
                failure: Some(ignite_core::protocol::hub::TipFailure {
                    checks: vec![mac_key, linux_key],
                    unverified_commits: Vec::new(),
                }),
                failed_descendant: None,
            },
            at(3.0),
        )
        .unwrap();

        // Neither platform has completed yet: upkeep waits.
        assert!(
            file_latest_failed_tip(&mut conn, at(4.0))
                .unwrap()
                .is_empty()
        );
        assert_eq!(tips::unowned_failure_count(&conn, &bbbb).unwrap(), 2);

        // macOS finishes while Linux is still offline: pin stays on `bbbb`,
        // but macOS failures must be filed immediately without waiting for Linux.
        let finish = |platform| Command::Finished {
            commit: bbbb.clone(),
            platform,
            broken_build: false,
        };
        candidate_round::apply(&mut conn, &finish(Os::Macos), at(5.0)).unwrap();
        assert_eq!(
            candidate_round::status(&conn).unwrap().unwrap().pinned,
            Some(bbbb.clone())
        );

        assert_eq!(file_latest_failed_tip(&mut conn, at(6.0)).unwrap().len(), 1);
        let open = tips::open_regressions(&conn).unwrap();
        assert!(open.iter().any(|(c, _)| c == "client-test:freeze_install"));
        assert!(!open.iter().any(|(c, _)| c == "oracle:linux_only"));
        assert_eq!(tips::unowned_failure_count(&conn, &bbbb).unwrap(), 1);

        // Once Linux completes, the remaining Linux failure is filed too.
        candidate_round::apply(&mut conn, &finish(Os::Linux), at(7.0)).unwrap();
        assert_eq!(file_latest_failed_tip(&mut conn, at(8.0)).unwrap().len(), 1);
        assert_eq!(tips::unowned_failure_count(&conn, &bbbb).unwrap(), 0);
    }
}
