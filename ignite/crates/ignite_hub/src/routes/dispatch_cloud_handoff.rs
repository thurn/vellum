//! The note a cloud session's give-back leaves for the next worker: which command it last ran,
//! whether that command finished, and where its saved work is.

use std::fmt::Write as _;

use rusqlite::{Connection, OptionalExtension, params};

use ignite_core::ids::CloudSessionId;
use ignite_core::protocol::hub::Release;
use ignite_core::time::Timestamp;
use ignite_store::hub::cloud_tokens;

use super::super::{Response, sql_failure, store_failure};
use super::saved_prefix;

/// The verbs and checkout stages an attached command reports progress under, which a give-back
/// note may name. Anything else the worker sent is left out of the note.
pub(super) const PROGRESS_VERBS: &[&str] = &[
    "run",
    "test",
    "build",
    "native",
    "check",
    "land",
    "start",
    "checkout-fetch",
    "checkout-binary",
    "checkout-build",
    "checkout-daemon",
    "land-release-build",
];

/// A completion record survived the turn. A progress heartbeat only says a verb was running.
/// `in_flight` is the verb that last reported progress, and when: the successor needs to know
/// whether that operation finished, so it neither repeats a completed command nor trusts an
/// unfinished one.
pub(super) fn record_completed_command(
    conn: &Connection,
    release: &mut Release,
    session: &CloudSessionId,
    in_flight: Option<(&str, Timestamp)>,
) -> Result<(), Response> {
    // Command arguments, output and other free-form record fields may contain credentials.
    let command: Option<(i64, String, String, String)> = conn
        .query_row(
            "SELECT id, verb, outcome, at FROM records
             WHERE ticket = ?1 AND machine = ?2 AND session = ?3
             AND verb IN ('run', 'test', 'build', 'native', 'check', 'land')
             AND outcome IN ('pass', 'fail', 'flaky')
             ORDER BY at DESC, id DESC LIMIT 1",
            params![
                release.ticket.as_str(),
                release.machine.as_str(),
                session.as_str()
            ],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .optional()
        .map_err(sql_failure)?;
    // A record is written when its command ends, so one at or after the last progress report
    // of the same verb is that command's result.
    let finished = match (&command, in_flight) {
        (Some((_, verb, _, at)), Some((running, since))) => {
            verb == running && at.parse::<Timestamp>().is_ok_and(|at| at >= since)
        }
        _ => false,
    };
    if let Some((id, verb, outcome, _)) = &command {
        let _ = write!(
            release.reason,
            " The hub's last completed command was `{verb}` (record #{id}, outcome {outcome})."
        );
        if finished {
            let _ = write!(
                release.reason,
                " It is the `{verb}` that last reported progress, which finished before the turn failed; do not repeat it unless the tree has changed since."
            );
        }
    } else {
        release
            .reason
            .push_str(" The hub has no completed command record for this turn.");
    }
    if let Some((verb, at)) = in_flight.filter(|_| !finished) {
        let _ = write!(
            release.reason,
            " The `{verb}` that reported progress at {at} has no completion record, so its outcome is unknown."
        );
        if verb == "land" {
            release
                .reason
                .push_str(" Check whether the ticket landed before landing again.");
        }
    }
    release
        .reason
        .push_str(" The outcome of commands without a completion record is unknown.");
    Ok(())
}

/// Read the bundle marker under the release lock so a push recorded after the
/// launcher's status read is included in the same handoff as the release note.
pub(super) fn record_handoff(
    conn: &Connection,
    release: &mut Release,
    session: &CloudSessionId,
    saved: Option<String>,
    observed: bool,
) -> Result<(), Response> {
    let ticket = &release.ticket;
    if observed {
        let last: Option<u32> = conn
            .query_row(
                "SELECT max(n) FROM comments WHERE ticket = ?1 AND author = ?2",
                params![ticket.as_str(), session.as_str()],
                |row| row.get(0),
            )
            .map_err(sql_failure)?;
        if let Some(n) = last {
            let _ = write!(
                release.reason,
                " See ticket comment #{n} for the worker's last update."
            );
        }
    }
    if let Some(at) =
        cloud_tokens::session_bundle_at(conn, ticket, session).map_err(|e| store_failure(&e))?
    {
        let branch = saved_prefix(conn)?
            .map(|prefix| format!("{prefix}{ticket}"))
            .or(saved);
        if let Some(branch) = branch {
            let _ = write!(
                release.reason,
                " The last bundle from {session} was saved in {branch} at {at}. `ignite start` resumes from it. Verify any later edits."
            );
            release.branch = Some(branch);
        } else {
            let _ = write!(
                release.reason,
                " The hub saved a bundle from {session} at {at} but has no ref recorded. Check the ticket history before restarting."
            );
        }
    } else if observed {
        let _ = write!(
            release.reason,
            " The hub recorded no bundle from {session}."
        );
        let previous = super::super::load(conn, ticket.as_str())?;
        if let Some(branch) = previous
            .metadata
            .get(super::super::SAVED_BRANCH)
            .and_then(|v| v.as_str())
        {
            let _ = write!(
                release.reason,
                " `ignite start` resumes the earlier handoff in {branch}. Review the ticket history for later work."
            );
        } else {
            release.reason.push_str(" No earlier ref is recorded. Review the ticket history and staging before redoing the work.");
        }
    }
    Ok(())
}
