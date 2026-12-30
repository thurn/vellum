//! The claim, landing, release and close of a cloud session (`POST /cloud/v1/claim`, `/landed`,
//! `/release` and `/close`), which run the private routes' own handlers with the ticket, machine and session
//! that the session's work token names.
//!
//! A cloud session's ticket was reserved for the pseudo-machine `cloud` (see
//! `dispatch_cloud.rs`), and the session claims it as its own machine, `cloud-<session>`, with
//! the reservation's code, which the hub reads itself because the session never sees it.
//!
//! The hub claims the ticket for the session when the launcher registers the session it started
//! ([`claim_at_launch`]), so the ticket is in progress from the launch. A fresh container needs
//! minutes to clone the repository and build Ignite before the session runs `ignite start`, and
//! until then the ticket looked open and unworked although a session was starting on it. The
//! session's own claim then finds the ticket held and records the tree it works in. Until it
//! does, the launcher still treats the session as not having claimed (see `open_sessions`).

use rusqlite::{Connection, TransactionBehavior, params};
use serde_json::{Value, json};

use ignite_core::ids::{CloudSessionId, Commit, MachineId, SessionId, TicketId, TreeId};
use ignite_core::protocol::Class;
use ignite_core::protocol::cloud::{
    CloudProgress, CloudProvider, CloudRelease, CloudSetupReport, SetupState,
};
use ignite_core::protocol::hub::{
    Claim, Close, DiskObservation, Landed, Record, Release, ReleaseCause,
};
use ignite_core::protocol::tickets::{Operation, Status};
use ignite_core::time::Timestamp;
use ignite_store::hub::{cloud_tokens, fleet, transcripts};

use super::families::routing::CLOUD_MACHINE;
use super::machines::cloud::CLOUD_MACHINE_PREFIX;
use super::{
    Response, apply_in, canonical, claim_reserved, conflict, failure, landed, load, note_history,
    set_columns, sql_failure, store_failure,
};

/// Who a cloud route acts as: the token's ticket, the session's machine and the session.
pub struct CloudWorker {
    pub ticket: TicketId,
    pub machine: MachineId,
    pub session: SessionId,
}

/// The account a cloud reservation's session runs in; an empty provider means `claude`.
pub(super) fn account_of_reservation(provider: Option<&str>) -> String {
    provider
        .filter(|name| !name.is_empty())
        .unwrap_or(CloudProvider::Claude.as_str())
        .to_owned()
}

/// Claims the worker's ticket in `tree` from the cloud's reservation and answers its
/// `TicketBrief`. A claim the session already holds answers the same brief again; a ticket with
/// no live reservation for `cloud` answers 409.
pub fn claim_for_cloud(
    conn: &mut Connection,
    worker: &CloudWorker,
    tree: TreeId,
    now: Timestamp,
) -> Response {
    let id = worker.ticket.as_str();
    let answer = (|| {
        let ticket = load(conn, id)?;
        let held = ticket.status == Status::InProgress
            && ticket.assignee.as_deref() == Some(worker.session.as_str());
        let mut account = None;
        let code = match fleet::reservation_of(conn, id).map_err(|e| store_failure(&e))? {
            Some((machine, code, provider)) if machine == CLOUD_MACHINE => {
                account = Some(account_of_reservation(provider.as_deref()));
                Some(code)
            }
            _ if held => None,
            _ => {
                return Err(conflict(
                    &format!("{id} has no live reservation for the cloud"),
                    Some(&ticket),
                ));
            }
        };
        if held && ticket.tree.is_none() {
            // The hub claimed the ticket when the session launched; this is the session's own
            // claim, which says where it works.
            set_columns(
                conn,
                id,
                worker.session.as_str(),
                &[("tree", Value::from(tree.as_str()))],
                now,
            )
            .map_err(|e| store_failure(&e))?;
        }
        let claim = Claim {
            ticket: worker.ticket.clone(),
            machine: worker.machine.clone(),
            session: worker.session.clone(),
            tree,
            code,
        };
        let response = claim_reserved(conn, &claim, CLOUD_MACHINE, now, false)?;
        // The session's first checkout. A repeat of the claim finds the tree recorded.
        if ticket.tree.is_none() && response.status == 200 {
            let thread = worker.machine.as_str();
            let thread = thread.strip_prefix(CLOUD_MACHINE_PREFIX).unwrap_or(thread);
            let actor = worker.session.as_str();
            checkout_step(conn, id, thread, None, now).map_err(|e| store_failure(&e))?;
            note_history(conn, id, actor, "cloud_checkout", &Value::from(thread), now)
                .map_err(|e| store_failure(&e))?;
        }
        // The session claimed before its launch was registered.
        if let Some(account) = account.filter(|_| !held && response.status == 200) {
            transcripts::record_account(conn, worker.session.as_str(), &account, now)
                .map_err(|e| store_failure(&e))?;
        }
        Ok(response)
    })();
    answer.unwrap_or_else(|response| response)
}

/// Adds to the ticket's history that the worker in `session` traded its launch code, which
/// confirms that it runs. A code is traded once, so each launch has at most one such entry.
pub fn note_claim(
    conn: &Connection,
    ticket: &TicketId,
    session: &CloudSessionId,
    now: Timestamp,
) -> ignite_store::Result<()> {
    let thread = Value::from(session.as_str());
    note_history(
        conn,
        ticket.as_str(),
        "ignite",
        "cloud_worker_claim",
        &thread,
        now,
    )
}

/// The launcher needs the latest heartbeat. History also needs the first one of each
/// step, so a five-minute heartbeat does not reset the elapsed time. Use the hub's
/// clock for both, including when a newer executable takes over from the first.
pub fn note_progress(
    conn: &mut Connection,
    grant: &cloud_tokens::Grant,
    progress: &CloudProgress,
    now: Timestamp,
) -> ignite_store::Result<bool> {
    let verb = progress.verb.as_str();
    let executable = progress.executable_commit.as_ref();
    let step = match verb {
        "checkout-fetch" | "checkout-binary" | "checkout-build" | "checkout-daemon"
        | "land-release-build" => Some(verb),
        "land-release-build-finished" => None,
        // The daemon reports start while it leases the tree, then claims it.
        "start" => Some("checkout-lease"),
        _ => return cloud_tokens::record_progress(conn, grant, verb, executable, now),
    };
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if !cloud_tokens::record_progress(&tx, grant, verb, executable, now)? {
        return Ok(false);
    }
    let id = grant.ticket.as_str();
    let thread = grant.session.as_str();
    let pending: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM tickets WHERE id = ?1 AND tree IS NULL)",
        [id],
        |row| row.get(0),
    )?;
    if pending || matches!(verb, "land-release-build" | "land-release-build-finished") {
        checkout_step(&tx, id, thread, step, now)?;
    }
    tx.commit()?;
    Ok(true)
}

/// Keep a bounded sequence per launch. A retry that returns to a previous step
/// gets its own interval. Repeated reports of the current step add nothing.
fn checkout_step(
    conn: &Connection,
    id: &str,
    thread: &str,
    next: Option<&str>,
    now: Timestamp,
) -> ignite_store::Result<()> {
    // Each interval adds a beginning and an end. Always leave room for its end.
    const MAX_ENTRIES: u32 = 48;
    // SQLite takes the other columns from the row with the greatest sequence number.
    let (count, previous, since): (u32, Option<String>, Option<String>) = conn.query_row(
        "SELECT count(*), json_extract(change, '$.cloud_checkout_begin[1].step'), at, max(seq)
           FROM history WHERE ticket = ?1
             AND (json_extract(change, '$.cloud_checkout_begin[1].thread') = ?2
               OR json_extract(change, '$.cloud_checkout_step[1].thread') = ?2)",
        params![id, thread],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    if previous.as_deref() == next || count >= MAX_ENTRIES {
        return Ok(());
    }
    if let (Some(step), Some(since)) = (previous, since)
        && let Ok(since) = Timestamp::parse(&since)
    {
        let seconds = now.seconds_since(since).max(0.0);
        let entry = json!({"thread": thread, "step": step, "seconds": seconds});
        note_history(conn, id, "ignite", "cloud_checkout_step", &entry, now)?;
    }
    if let Some(step) = next
        && count + 1 < MAX_ENTRIES
    {
        let entry = json!({"thread": thread, "step": step});
        note_history(conn, id, "ignite", "cloud_checkout_begin", &entry, now)?;
    }
    Ok(())
}

/// The most setup steps one launch adds to its ticket's history. A setup has about a dozen steps,
/// and one that retries without end still shows its latest report in the fleet status.
const MAX_SETUP_ENTRIES: u32 = 48;

/// Keeps `report` as the latest step of its launch's setup, which the fleet status shows, and adds
/// it to the ticket's history. A repeated setup completes its first steps again at once, so a step
/// the launch has already completed adds no second entry. Returns false for a code that can no
/// longer be traded. The ticket, its claim and the code's life are left as they are.
pub fn note_setup(
    conn: &mut Connection,
    report: &CloudSetupReport,
    now: Timestamp,
) -> ignite_store::Result<bool> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let code = report.code.trim();
    let Some((ticket, session)) = cloud_tokens::record_setup(&tx, code, &report.label(), now)?
    else {
        return Ok(false);
    };
    let (entries, completed): (u32, bool) = tx.query_row(
        "SELECT count(*),
                coalesce(max(json_extract(change, '$.cloud_setup[1].state') = 'completed'
                         AND json_extract(change, '$.cloud_setup[1].step') = ?3), 0)
         FROM history
         WHERE ticket = ?1 AND json_extract(change, '$.cloud_setup[1].thread') = ?2",
        params![ticket.as_str(), session.as_str(), report.step],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    if entries < MAX_SETUP_ENTRIES && !(completed && report.state == SetupState::Completed) {
        let mut entry = json!({
            "thread": session, "step": report.step, "state": report.state,
            "seconds": report.seconds,
        });
        if let Some(attempt) = report.attempt {
            entry["attempt"] = json!(attempt);
        }
        note_history(&tx, ticket.as_str(), "ignite", "cloud_setup", &entry, now)?;
    }
    tx.commit()?;
    Ok(true)
}

/// Records the landing in `body` of the worker's ticket. The body's ticket, machine and session
/// must be the worker's (400 otherwise). The session takes no successor, since a cloud session
/// works one ticket, so ordinary dispatch offers the next ticket of its chain.
pub fn land_for_cloud(
    conn: &mut Connection,
    worker: &CloudWorker,
    mut body: Landed,
    now: Timestamp,
    test_paths: &[String],
) -> Response {
    let answer = (|| {
        body.ticket = canonical(conn, &body.ticket)?;
        if body.ticket != worker.ticket
            || body.machine != worker.machine
            || body.session != worker.session
        {
            return Err(failure(
                400,
                "a cloud landing names the token's own ticket, machine and session",
            ));
        }
        body.defer_successor = true;
        landed(conn, &body, now, test_paths)
    })();
    answer.unwrap_or_else(|response| response)
}

/// Only a new landing reaches this point, after the grant and the current holder have
/// been checked. The sample supplies measurements only. All identities come from the claim.
pub(super) fn record_gate(
    tx: &rusqlite::Transaction<'_>,
    landed: &Landed,
    ticket: &ignite_core::protocol::tickets::Ticket,
) -> Result<(), Response> {
    let Some(sample) = &landed.cloud_gate else {
        return Ok(());
    };
    let record = Record {
        ticket: Some(landed.ticket.clone()),
        session: Some(landed.session.clone()),
        tree: ticket.tree.clone(),
        ..Record::timing(
            landed.machine.clone(),
            Class::Land,
            sample.at,
            sample.ignite.clone(),
        )
    }
    .disk_sample(
        "land",
        sample.started,
        sample.peak_memory_bytes,
        DiskObservation::Progress {
            min_free_bytes: sample.min_free_bytes,
            total_bytes: sample.total_bytes,
            packs: sample.packs.clone(),
        },
    );
    ignite_store::hub::records::insert_one(tx, &record).map_err(|e| store_failure(&e))?;
    Ok(())
}

/// Gives the worker's ticket back as the worker's own release, with `saved` as the branch its
/// work was saved to: the ref the hub pushed the session's last bundle to, if it sent one. The
/// session's `release` says why, what the ticket needs and which paths the saved work changes.
pub fn release_for_cloud(
    conn: &mut Connection,
    worker: &CloudWorker,
    release: CloudRelease,
    saved: Option<String>,
    now: Timestamp,
) -> Response {
    // The session says why it gives the ticket back. Until it did, every cloud release was
    // recorded as `GaveUp`: in a landings freeze, a session whose `ignite land` was refused
    // released the finished work, and dispatch offered it to the next cloud session at once
    // because no landing retry was recorded. Only the causes a session finds for itself are
    // honoured; any other (one that names Ignite or the operator ending the work) is read as
    // giving up, so a session cannot keep its release from being counted.
    let cause = match release.cause {
        cause @ (ReleaseCause::LandingFreeze | ReleaseCause::CloudEnvironment) => cause,
        _ => ReleaseCause::GaveUp,
    };
    let release = Release {
        ticket: worker.ticket.clone(),
        machine: worker.machine.clone(),
        session: worker.session.clone(),
        reason: release.reason,
        needs: release.needs,
        branch: saved,
        files: release.files,
        saved_commits: None,
        cause,
        recovery: None,
        hold: release.hold,
        restoration_refused: release.restoration_refused,
        incompatible: release
            .incompatible
            .filter(|_| cause == ReleaseCause::CloudEnvironment),
    };
    super::releasing::release(conn, &release, now).unwrap_or_else(|response| response)
}

/// Closes the worker's ticket, which needs no landing, with `reason` as the note, through the
/// fleet's own close (`ignite close`), so it is refused as a fleet close is, for example while a
/// regression ticket blocks closing. `ticket` is what the session asked to close, and must be
/// the worker's own (400 otherwise). Closing frees the worker, and revokes the work token through
/// the trigger that ends a ticket's cloud work when it closes.
pub fn close_for_cloud(
    conn: &mut Connection,
    worker: &CloudWorker,
    ticket: &TicketId,
    reason: String,
    replaced_by: Option<Commit>,
    now: Timestamp,
) -> Response {
    let answer = (|| {
        if canonical(conn, ticket)? != worker.ticket {
            return Err(failure(
                400,
                &format!(
                    "a cloud session closes only its own ticket, {}",
                    worker.ticket
                ),
            ));
        }
        let close = Close {
            ticket: worker.ticket.clone(),
            machine: worker.machine.clone(),
            session: worker.session.clone(),
            reason,
            allow_off: false,
            replaced_by,
        };
        super::close(conn, &close, now)
    })();
    answer.unwrap_or_else(|response| response)
}

/// Claims `ticket` for the cloud session `session` that the launcher has just started and
/// registered, taking the cloud's live reservation in the same transaction, so the ticket is in
/// progress from the launch. Returns false, changing nothing, when the cloud holds no live
/// reservation of it. A second call for the same session finds the claim made and returns true.
pub fn claim_at_launch(
    conn: &mut Connection,
    ticket: &TicketId,
    session: &CloudSessionId,
    now: Timestamp,
) -> Result<bool, Response> {
    let invalid = |e: &dyn std::fmt::Display| failure(500, &e.to_string());
    let machine =
        MachineId::new(format!("{CLOUD_MACHINE_PREFIX}{session}")).map_err(|e| invalid(&e))?;
    let session_id = SessionId::new(session.as_str()).map_err(|e| invalid(&e))?;
    let id = ticket.as_str();
    let mut tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(sql_failure)?;
    fleet::lapse(&tx, now).map_err(|e| store_failure(&e))?;
    let current = load(&tx, id)?;
    if current.status == Status::InProgress && current.assignee.as_deref() == Some(session.as_str())
    {
        return Ok(true);
    }
    let provider = match fleet::reservation_of(&tx, id).map_err(|e| store_failure(&e))? {
        Some((reserved_for, _, provider)) if reserved_for == CLOUD_MACHINE => provider,
        _ => return Ok(false),
    };
    fleet::release_reservation(&tx, id).map_err(|e| store_failure(&e))?;
    let account = account_of_reservation(provider.as_deref());
    transcripts::record_account(&tx, session.as_str(), &account, now)
        .map_err(|e| store_failure(&e))?;
    let ops = vec![Operation::Claim { id: id.to_owned() }];
    apply_in(&mut tx, ops, &session_id, &machine, now)?;
    set_columns(
        &tx,
        id,
        session.as_str(),
        &[
            ("session", Value::from(session.as_str())),
            ("provider", json!(provider)),
            // A reopened ticket can still name an earlier worker's tree, and a tree is what
            // says that this session has run `ignite start`.
            ("tree", Value::Null),
        ],
        now,
    )
    .map_err(|e| store_failure(&e))?;
    tx.commit().map_err(sql_failure)?;
    Ok(true)
}
