//! The cloud launcher's routes on the private listener (see [`ignite_core::protocol::cloud`]).
//! Each answers only the machine that `[pool.cloud] launcher` names, with 403 to any other.
//!
//! - `POST /cloud/launches` turns the cloud's live reservation of a ticket, whether dispatch or
//!   the operator's `ignite fleet cloud launch` made it, into a [`CloudLaunch`]: it mints the
//!   ticket's one-time code and names the session's model tier and the hub's cloud listener,
//!   everything the launcher puts in the session's first prompt. The request's provider must
//!   be the reservation's. A Codex request names the native thread the launcher already
//!   prewarmed, and the code is bound to that thread when it is minted, so no other session
//!   can be registered on it.
//! - `POST /cloud/sessions/started` adds to a ticket's history when the provider started a
//!   session's turn. With the hub's own entries, the history then tells a launch's stages apart:
//!   the assignment (`machine` set to `cloud-<session>`), the provider's start
//!   (`cloud_provider_start`), each step of its container's setup
//!   (`cloud_setup`), the worker's trade of its code (`cloud_worker_claim`),
//!   each observed checkout interval (`cloud_checkout_step`) and its first checkout
//!   (`cloud_checkout`). A stage that was not seen has no entry.
//! - `POST /cloud/sessions/release` gives back a ticket the launcher started a session for:
//!   the cloud's reservation of it, or the claim of the session's machine `cloud-<session>`,
//!   which no other route lets the launcher release since the claim is another machine's. The
//!   hub makes that claim when the session is registered, so a session that never ran
//!   `ignite start` is released with [`ReleaseCause::NotStarted`], which is not counted against
//!   the ticket.
//!
//! A stop of a cloud claim, by `ignite pool stop` or by upkeep, goes through [`release_stopped`].
//! - `GET` and `PUT /cloud/routines/<tier>` read and record the routine a tier's sessions start
//!   from, kept in the hub setting `cloud.routines.<tier>` with the model it was made for.

use std::fmt::Write as _;

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde_json::json;

use ignite_core::config::CloudPool;
use ignite_core::ids::{CloudSessionId, MachineId, SessionId, TicketId};
use ignite_core::protocol::cloud::{
    CloudLaunch, CloudLaunchRequest, CloudProvider, CloudRoutine, CloudSessionRelease,
    CloudSessionReleased, CloudSessionStart, CloudSessionStartNoted, DEFAULT_TIER, LAUNCHES_ROUTE,
    OpenCloudSession, RELEASE_ROUTE, ROUTINES_ROUTE, STARTED_ROUTE,
};
use ignite_core::protocol::hub::{Release, ReleaseCause};
use ignite_core::protocol::tickets::{BatchRequest, Operation, Ticket};
use ignite_core::time::Timestamp;
use ignite_store::hub::{batch, cloud_launches, cloud_tokens, fleet, pins};

use super::families::routing::{CLOUD_MACHINE, Routing};
use super::machines::cloud::CLOUD_MACHINE_PREFIX;
use super::{Answer, Request, Response, failure, note_history, sql_failure, store_failure};
use crate::staging_landings::{StagingCheck, StagingRepo, close_if_landed};

/// Answers a launcher route, or `None` for any other path.
pub fn handle(conn: &mut Connection, request: &Request, now: Timestamp) -> Option<Response> {
    handle_with_staging(conn, request, None, now)
}

/// Like [`handle`], also checking `staging` for already-landed commits before releasing a
/// claimed ticket.
pub fn handle_with_staging(
    conn: &mut Connection,
    request: &Request,
    staging: Option<&StagingRepo>,
    now: Timestamp,
) -> Option<Response> {
    let method = request.method.as_str();
    let path = request.path.as_str();
    let answer = if path == LAUNCHES_ROUTE {
        only(method, "POST").and_then(|()| launch(conn, request, now))
    } else if path == STARTED_ROUTE {
        only(method, "POST").and_then(|()| started(conn, request, now))
    } else if path == RELEASE_ROUTE {
        only(method, "POST").and_then(|()| release(conn, request, staging, now))
    } else {
        let tier = path
            .strip_prefix(ROUTINES_ROUTE)
            .filter(|tier| !tier.is_empty() && !tier.contains('/'))?;
        match method {
            "GET" => routine(conn, request, tier),
            "PUT" => set_routine(conn, request, tier),
            _ => Err(failure(405, "use GET or PUT for a tier's routine")),
        }
    };
    Some(answer.unwrap_or_else(|refusal| refusal))
}

fn only(method: &str, wanted: &str) -> Result<(), Response> {
    if method == wanted {
        Ok(())
    } else {
        Err(failure(405, &format!("use {wanted} for this route")))
    }
}

/// The request's machine is the cloud's launcher. Returns the cloud's settings.
fn launcher(conn: &Connection, request: &Request) -> Result<CloudPool, Response> {
    let Some(writer) = &request.writer else {
        return Err(failure(401, "Missing or unknown token"));
    };
    let routing = Routing::load(conn).map_err(|e| store_failure(&e))?;
    let Some(cloud) = routing.cloud else {
        return Err(failure(404, "no [pool.cloud] is configured"));
    };
    let name = fleet::dispatch_capabilities(conn, writer.machine.as_str())
        .map_err(|e| store_failure(&e))?
        .map_or_else(|| writer.machine.to_string(), |(name, _, _)| name);
    if !name.eq_ignore_ascii_case(&cloud.launcher) {
        return Err(failure(
            403,
            &format!("only {} launches cloud sessions", cloud.launcher),
        ));
    }
    Ok(cloud)
}

/// `POST /cloud/launches`: mints the code of a ticket the cloud holds a live reservation of, for
/// a launch of the reservation's provider. Every refusal comes before the code is minted.
fn launch(conn: &mut Connection, request: &Request, now: Timestamp) -> Answer {
    let cloud = launcher(conn, request)?;
    let body: CloudLaunchRequest = super::body(request)?;
    let Some(listener) = cloud.listener.clone() else {
        return Err(failure(
            409,
            "[pool.cloud] names no listener, so no cloud session could reach the hub",
        ));
    };
    let ticket = super::canonical(conn, &body.ticket)?;
    let reserved =
        cloud_launches::provider_of(conn, &ticket, CLOUD_MACHINE, Some(&body.reservation), now)
            .map_err(|e| store_failure(&e))?;
    let Some(reserved) = reserved else {
        return Err(failure(
            409,
            &format!("the cloud holds no live reservation of {ticket} with that code"),
        ));
    };
    if cloud.service(reserved.as_deref()) != Some(body.provider) {
        let reserved = reserved.unwrap_or_default();
        return Err(failure(
            409,
            &format!(
                "{ticket} is reserved for {reserved}, not {}",
                body.provider.as_str()
            ),
        ));
    }
    let session = launched_session(&cloud, &body)?;
    let mut tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(sql_failure)?;
    // A manual launch's reservation is given to the launcher until its code is minted.
    let waited = cloud_launches::mark_launched(&tx, &ticket, now).map_err(|e| store_failure(&e))?;
    let tier = pins::model_labels(&tx, ticket.as_str())
        .map_err(|e| store_failure(&e))?
        .tier
        .unwrap_or_else(|| DEFAULT_TIER.to_owned());
    let minted = cloud_tokens::mint_code(&tx, &ticket, now).map_err(|e| store_failure(&e))?;
    if let Some(session) = session {
        cloud_tokens::register_session(&tx, &ticket, session, now)
            .map_err(|e| store_failure(&e))?;
    }
    cloud_launches::hold_until(&tx, &ticket, minted.expires_at).map_err(|e| store_failure(&e))?;
    if waited {
        let comment = match session {
            Some(id) => format!("Cloud launch started (session {id})."),
            None => "Cloud launch started.".to_owned(),
        };
        let batch = BatchRequest {
            preconditions: Vec::new(),
            ops: vec![Operation::Comment {
                id: ticket.to_string(),
                text: comment,
            }],
        };
        batch::apply_in(&mut tx, &batch, &cloud.launcher, CLOUD_MACHINE, now)
            .map_err(|e| store_failure(&e))?;
    }
    tx.commit().map_err(sql_failure)?;
    Ok(Response::json(
        200,
        &json!(CloudLaunch {
            ticket,
            tier,
            code: minted.code,
            code_expires_at: minted.expires_at,
            listener,
            provider: body.provider,
        }),
    ))
}

/// The session a launch names, checked against its provider: a Codex launch must name a native
/// thread's UUID, and needs a driver this Ignite can run; a Claude launch starts its session
/// later and may name none but a `cse_` one.
fn launched_session<'a>(
    cloud: &CloudPool,
    body: &'a CloudLaunchRequest,
) -> Result<Option<&'a ignite_core::ids::CloudSessionId>, Response> {
    match body.provider {
        CloudProvider::Codex => {
            if let Err(reason) = cloud.codex_driver() {
                return Err(failure(
                    503,
                    &format!("Codex sessions are unavailable: {reason}"),
                ));
            }
            match &body.session {
                Some(thread) if thread.is_codex_thread() => Ok(Some(thread)),
                _ => Err(failure(
                    409,
                    "a Codex launch names the native thread it prewarmed, by its UUID",
                )),
            }
        }
        CloudProvider::Claude => match &body.session {
            Some(session) if session.is_codex_thread() => Err(failure(
                409,
                &format!("{session} is a Codex thread, not a Claude session"),
            )),
            _ => Ok(None),
        },
    }
}

/// `POST /cloud/sessions/release`: drops the cloud's reservation of the ticket, or releases the
/// claim of the session's machine with the launcher's reason, as Ignite taking the ticket back.
///
/// A session sends its committed work to the ticket's saved-work ref as it goes, so one that
/// went silent may have left work there. When its work token pushed a bundle, the release
/// records the ref the launcher names as the ticket's saved work, as the session's own release
/// would, and the note says where the work is, so the next worker resumes from it.
fn release(
    conn: &mut Connection,
    request: &Request,
    staging: Option<&StagingRepo>,
    now: Timestamp,
) -> Answer {
    launcher(conn, request)?;
    let body: CloudSessionRelease = super::body(request)?;
    let ticket = super::canonical(conn, &body.ticket)?;
    if body.reservation_only {
        let session = body
            .session
            .ok_or_else(|| failure(400, "a reservation-only release names its session"))?;
        let dropped = release_reservation(conn, &ticket, &session, now)?;
        if dropped {
            return Ok(released(true));
        }
        return release_unstarted(conn, &ticket, &session, body.reason, now).map(released);
    }
    if let Some(session) = &body.session {
        let machine = format!("{CLOUD_MACHINE_PREFIX}{session}");
        let held: Option<(Option<String>, bool)> = conn
            .query_row(
                "SELECT assignee, tree IS NOT NULL FROM tickets
                 WHERE id = ?1 AND status = 'in_progress' AND machine = ?2",
                params![ticket.as_str(), machine],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(sql_failure)?;
        if let Some((Some(assignee), started)) = held {
            if body.observed.is_some() && assignee != session.as_str() {
                return Ok(released(false));
            }
            let invalid = |e: &dyn std::fmt::Display| failure(500, &e.to_string());
            let machine_id = MachineId::new(&machine).map_err(|e| invalid(&e))?;
            let session_id = SessionId::new(&assignee).map_err(|e| invalid(&e))?;
            if let Some(repo) = staging {
                let mut check = StagingCheck::new(repo);
                if close_if_landed(conn, &mut check, &ticket, &machine_id, &session_id, now)
                    .map_err(|e| failure(502, &e.to_string()))?
                {
                    return Ok(released(false));
                }
            }
            let release = Release {
                ticket,
                machine: machine_id,
                session: session_id,
                reason: body.reason,
                needs: None,
                branch: None,
                // The hub did not diff the bundle it pushed, so the ticket keeps whatever saved
                // files an earlier release recorded.
                files: Vec::new(),
                saved_commits: None,
                // The hub claimed the ticket when the session launched. A session that never
                // ran `ignite start` failed to start, which says nothing about the ticket.
                cause: if started {
                    ReleaseCause::TakenBack
                } else {
                    ReleaseCause::NotStarted
                },
                recovery: None,
                hold: None,
                restoration_refused: false,
                incompatible: None,
            };
            return release_claim(
                conn,
                Some(session),
                body.saved,
                release,
                body.observed.as_ref(),
                now,
            )
            .map(released);
        }
        // A retry for a previous session must never drop another launch's reservation.
        return release_reservation(conn, &ticket, session, now).map(released);
    }
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(sql_failure)?;
    let dropped = tx
        .execute(
            "DELETE FROM reservations WHERE ticket = ?1 AND machine = ?2",
            params![ticket.as_str(), CLOUD_MACHINE],
        )
        .map_err(sql_failure)?;
    if dropped > 0 {
        tx.execute(
            "UPDATE cloud_tokens SET revoked_at = ?2
             WHERE ticket = ?1 AND scope IN ('code', 'work') AND revoked_at IS NULL
               AND NOT (scope = 'code' AND used_at IS NOT NULL)",
            params![ticket.as_str(), now.to_string()],
        )
        .map_err(sql_failure)?;
    }
    tx.commit().map_err(sql_failure)?;
    Ok(released(dropped > 0))
}

/// Releases the claim of a cloud session's machine. When `session` pushed a bundle of its work,
/// the release records `saved`, the ref it was pushed to, and its note says so.
fn release_claim(
    conn: &mut Connection,
    session: Option<&CloudSessionId>,
    saved: Option<String>,
    release: Release,
    observed: Option<&OpenCloudSession>,
    now: Timestamp,
) -> Result<bool, Response> {
    super::releasing::release_when(conn, release, now, |tx, release| {
        if let Some(seen) = observed {
            // Before checkout only contact and attached command progress count.
            let open =
                super::machines::cloud::open_sessions(tx, now).map_err(|e| store_failure(&e))?;
            let Some(current) = open.iter().find(|current| {
                current.ticket == release.ticket
                    && current.since == seen.since
                    && current.session == seen.session
                    && current.contacted_at == seen.contacted_at
                    && current.last_progress == seen.last_progress
                    && (current.session.is_none() || current.last_post == seen.last_post)
            }) else {
                return Ok(false);
            };
            if let Some(account) = &current.account {
                let holds = super::usage::holds(tx, now).map_err(|e| store_failure(&e))?;
                if let Some(hold) = holds
                    .get(account)
                    .and_then(|windows| windows.iter().find(|h| h.family.is_none()))
                {
                    let _ = write!(
                        release.reason,
                        " The {account} account has a usage hold ({}).",
                        hold.describe()
                    );
                }
            }
            if let Some(at) = current.last_progress {
                let _ = write!(
                    release.reason,
                    " The last attached command reported progress at {at}."
                );
            }
            if let Some(session) = session.filter(|id| id.is_codex_thread()) {
                record_completed_command(tx, release, session)?;
            }
        }
        if let Some(session) = session {
            record_handoff(tx, release, session, saved, observed.is_some())?;
        }
        Ok(true)
    })
    .map(|reply| reply.is_some())
}

/// A completion record survived the turn. A progress heartbeat only says a verb was running.
fn record_completed_command(
    conn: &Connection,
    release: &mut Release,
    session: &CloudSessionId,
) -> Result<(), Response> {
    // Command arguments, output and other free-form record fields may contain credentials.
    let command: Option<(i64, String, String)> = conn
        .query_row(
            "SELECT id, verb, outcome FROM records WHERE ticket = ?1 AND machine = ?2 AND session = ?3
             AND verb IN ('run', 'test', 'build', 'native', 'check', 'land')
             AND outcome IN ('pass', 'fail', 'flaky')
             ORDER BY at DESC, id DESC LIMIT 1",
            params![
                release.ticket.as_str(),
                release.machine.as_str(),
                session.as_str()
            ],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()
        .map_err(sql_failure)?;
    if let Some((id, verb, outcome)) = command {
        let _ = write!(
            release.reason,
            " The hub's last completed command was `{verb}` (record #{id}, outcome {outcome})."
        );
    } else {
        release
            .reason
            .push_str(" The hub has no completed command record for this turn.");
    }
    release
        .reason
        .push_str(" The outcome of commands without a completion record is unknown.");
    Ok(())
}

/// Read the bundle marker under the release lock so a push recorded after the
/// launcher's status read is included in the same handoff as the release note.
fn record_handoff(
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
        let previous = super::load(conn, ticket.as_str())?;
        if let Some(branch) = previous
            .metadata
            .get(super::SAVED_BRANCH)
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

/// A claim a cloud session holds that is to be stopped.
pub(crate) struct CloudStop<'a> {
    pub ticket: &'a TicketId,
    /// The session ID in the holding machine's ID, `cloud-<session>`.
    pub cloud: &'a str,
    /// The ticket's assignee.
    pub holder: &'a str,
    /// The release comment.
    pub reason: String,
    /// Leave the work the session pushed unrecorded.
    pub discard: bool,
}

/// Stops a cloud session's claim at once. A cloud session's machine sends no heartbeat, so no
/// order can reach it: its work token and launch code are revoked, so that its later calls to
/// the hub fail and its landing is refused, and the hub releases the claim itself. When its
/// commit already reached `staging`, the ticket is closed instead. Returns what became of the
/// ticket, for the fleet's recent changes.
pub(crate) fn release_stopped(
    conn: &mut Connection,
    staging: Option<&StagingRepo>,
    stop: CloudStop<'_>,
    now: Timestamp,
) -> Result<&'static str, Response> {
    let invalid = |e: &dyn std::fmt::Display| failure(500, &e.to_string());
    let machine = format!("{CLOUD_MACHINE_PREFIX}{}", stop.cloud);
    let machine = MachineId::new(&machine).map_err(|e| invalid(&e))?;
    let holder = SessionId::new(stop.holder).map_err(|e| invalid(&e))?;
    conn.execute(
        "UPDATE cloud_tokens SET revoked_at = ?3
         WHERE ticket = ?1 AND session = ?2 AND scope IN ('code', 'work') AND revoked_at IS NULL",
        params![stop.ticket.as_str(), stop.cloud, now.to_string()],
    )
    .map_err(sql_failure)?;
    if let Some(repo) = staging {
        let mut check = StagingCheck::new(repo);
        if close_if_landed(conn, &mut check, stop.ticket, &machine, &holder, now)
            .map_err(|e| failure(502, &e.to_string()))?
        {
            return Ok("its commit had reached staging, so the ticket is closed");
        }
    }
    let saved = if stop.discard {
        None
    } else {
        saved_prefix(conn)?.map(|prefix| format!("{prefix}{}", stop.ticket))
    };
    let release = Release {
        ticket: stop.ticket.clone(),
        machine,
        session: holder,
        reason: stop.reason,
        needs: None,
        branch: None,
        files: Vec::new(),
        saved_commits: None,
        cause: ReleaseCause::Stopped,
        recovery: None,
        hold: None,
        restoration_refused: false,
        incompatible: None,
    };
    let session = CloudSessionId::new(stop.cloud).ok();
    release_claim(conn, session.as_ref(), saved, release, None, now)?;
    Ok("the ticket is open")
}

/// The `meta` key holding the prefix of the saved-work refs.
const SAVED_PREFIX: &str = "cloud.saved_prefix";

/// Records the prefix of the saved-work refs, such as `refs/ignite/tickets/`, for
/// [`release_stopped`] to name a stopped session's work.
pub(crate) fn publish_saved_prefix(conn: &Connection, prefix: &str) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO meta (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![SAVED_PREFIX, prefix],
    )?;
    Ok(())
}

fn saved_prefix(conn: &Connection) -> Result<Option<String>, Response> {
    conn.query_row(
        "SELECT value FROM meta WHERE key = ?1",
        [SAVED_PREFIX],
        |row| row.get(0),
    )
    .optional()
    .map_err(sql_failure)
}

/// Gives back the ticket the hub claimed for `session` at its launch, while the session has not
/// yet run `ignite start`, and revokes the session's credentials. Returns whether it did: a
/// session that has started keeps its ticket, and so does a Claude session that has traded its
/// code and is still building for `ignite start`. (A Codex thread is given back this way once its
/// turn has ended, after which it builds nothing.)
fn release_unstarted(
    conn: &mut Connection,
    ticket: &TicketId,
    session: &CloudSessionId,
    reason: String,
    now: Timestamp,
) -> Result<bool, Response> {
    let machine = format!("{CLOUD_MACHINE_PREFIX}{session}");
    let assignee: Option<String> = conn
        .query_row(
            "SELECT assignee FROM tickets
             WHERE id = ?1 AND status = 'in_progress' AND machine = ?2 AND tree IS NULL
               AND (?4 OR NOT EXISTS (SELECT 1 FROM cloud_tokens
                                      WHERE ticket = ?1 AND session = ?3 AND scope = 'code'
                                        AND used_at IS NOT NULL))",
            params![
                ticket.as_str(),
                machine,
                session.as_str(),
                session.is_codex_thread()
            ],
            |row| row.get(0),
        )
        .optional()
        .map_err(sql_failure)?
        .flatten();
    let Some(assignee) = assignee else {
        return Ok(false);
    };
    let invalid = |e: &dyn std::fmt::Display| failure(500, &e.to_string());
    let release = not_started(
        ticket,
        MachineId::new(&machine).map_err(|e| invalid(&e))?,
        SessionId::new(&assignee).map_err(|e| invalid(&e))?,
        reason,
    );
    super::releasing::release(conn, &release, now)?;
    conn.execute(
        "UPDATE cloud_tokens SET revoked_at = ?3
         WHERE ticket = ?1 AND session = ?2 AND scope IN ('code', 'work') AND revoked_at IS NULL",
        params![ticket.as_str(), session.as_str(), now.to_string()],
    )
    .map_err(sql_failure)?;
    Ok(true)
}

fn not_started(
    ticket: &TicketId,
    machine: MachineId,
    session: SessionId,
    reason: String,
) -> Release {
    Release {
        ticket: ticket.clone(),
        machine,
        session,
        reason,
        needs: None,
        branch: None,
        files: Vec::new(),
        saved_commits: None,
        cause: ReleaseCause::NotStarted,
        recovery: None,
        hold: None,
        restoration_refused: false,
        incompatible: None,
    }
}

/// Registration consumes the reservation. If the launcher stops following the session,
/// upkeep must still give back the claim once its unused code can no longer be traded.
pub(crate) fn release_expired_launch(
    conn: &mut Connection,
    ticket: &Ticket,
    now: Timestamp,
) -> ignite_store::Result<bool> {
    let (Some(machine), Some(session), None) = (&ticket.machine, &ticket.session, &ticket.tree)
    else {
        return Ok(false);
    };
    if machine.as_str().strip_prefix(CLOUD_MACHINE_PREFIX) != Some(session.as_str()) {
        return Ok(false);
    }
    // Use the code's own deadline. The launcher can register well after it was minted.
    // Recheck under the release lock in case a worker traded the code or the ticket moved.
    let expired = |conn: &Connection| {
        conn.query_row(
            "SELECT EXISTS (
                 SELECT 1 FROM tickets t JOIN cloud_tokens c ON c.ticket = t.id
                 WHERE t.id = ?1 AND t.status = 'in_progress' AND t.machine = ?2
                   AND t.assignee = ?3 AND t.session = ?3 AND t.tree IS NULL
                   AND c.session = ?3 AND c.scope = 'code' AND c.revoked_at IS NULL
                   AND c.used_at IS NULL AND c.expires_at <= ?4)",
            params![
                ticket.id.as_str(),
                machine.as_str(),
                session.as_str(),
                now.to_string()
            ],
            |row| row.get::<_, bool>(0),
        )
    };
    if !expired(conn)? {
        return Ok(false);
    }
    let release = not_started(
        &ticket.id,
        machine.clone(),
        session.clone(),
        format!("The cloud session {session} did not trade its one-time code before it expired."),
    );
    super::releasing::release_when(conn, release, now, |tx, _| expired(tx).map_err(sql_failure))
        .map(|reply| reply.is_some())
        .map_err(|response| {
            ignite_store::StoreError::Invalid(format!(
                "releasing the expired cloud launch of {} failed with status {}",
                ticket.id, response.status
            ))
        })
}

/// `POST /cloud/sessions/started`: adds the provider's start of a session's turn to the history
/// of the ticket, once, whether or not the session still holds it.
fn started(conn: &Connection, request: &Request, now: Timestamp) -> Answer {
    launcher(conn, request)?;
    let body: CloudSessionStart = super::body(request)?;
    let machine = format!("{CLOUD_MACHINE_PREFIX}{}", body.session);
    let wanted: bool = conn
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM history
                            WHERE ticket = ?1 AND json_extract(change, '$.machine[1]') = ?2)
                AND NOT EXISTS (SELECT 1 FROM history
                                WHERE ticket = ?1
                                  AND json_extract(change, '$.cloud_provider_start[1].thread') = ?3)",
            params![body.ticket.as_str(), machine, body.session.as_str()],
            |row| row.get(0),
        )
        .map_err(sql_failure)?;
    if wanted {
        let start = json!({"thread": body.session, "at": body.started_at});
        let id = body.ticket.as_str();
        note_history(conn, id, "ignite", "cloud_provider_start", &start, now)
            .map_err(|e| store_failure(&e))?;
    }
    let noted = CloudSessionStartNoted { noted: wanted };
    Ok(Response::json(200, &json!(noted)))
}

/// End the matching pre-claim launch and its credentials in one transaction. A new reservation
/// of this ticket may already exist, so the launch code has to belong to this reservation.
/// Returns whether it dropped the reservation.
fn release_reservation(
    conn: &mut Connection,
    ticket: &TicketId,
    session: &CloudSessionId,
    now: Timestamp,
) -> Result<bool, Response> {
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(sql_failure)?;
    let dropped = tx
        .execute(
            "DELETE FROM reservations
         WHERE ticket = ?1 AND machine = ?2 AND launched_at IS NOT NULL
           AND EXISTS (SELECT 1 FROM cloud_tokens
                       WHERE ticket = ?1 AND session = ?3 AND scope = 'code'
                         AND revoked_at IS NULL AND created_at = reservations.launched_at)",
            params![ticket.as_str(), CLOUD_MACHINE, session.as_str()],
        )
        .map_err(sql_failure)?;
    if dropped > 0 {
        tx.execute(
            "UPDATE cloud_tokens SET revoked_at = ?3
             WHERE ticket = ?1 AND session = ?2 AND scope IN ('code', 'work')
               AND revoked_at IS NULL",
            params![ticket.as_str(), session.as_str(), now.to_string()],
        )
        .map_err(sql_failure)?;
    }
    tx.commit().map_err(sql_failure)?;
    Ok(dropped > 0)
}

fn released(released: bool) -> Response {
    Response::json(200, &json!(CloudSessionReleased { released }))
}

/// `GET /cloud/routines/<tier>`.
fn routine(conn: &Connection, request: &Request, tier: &str) -> Answer {
    launcher(conn, request)?;
    match cloud_tokens::routine(conn, tier).map_err(|e| store_failure(&e))? {
        Some(routine) => Ok(Response::json(200, &json!(routine))),
        None => Err(failure(404, &format!("no routine is stored for {tier}"))),
    }
}

/// `PUT /cloud/routines/<tier>`: a [`CloudRoutine`] that replaces the tier's routine.
fn set_routine(conn: &Connection, request: &Request, tier: &str) -> Answer {
    launcher(conn, request)?;
    let routine: CloudRoutine = super::body(request)?;
    cloud_tokens::set_routine(conn, tier, &routine).map_err(|e| store_failure(&e))?;
    Ok(Response::json(200, &json!(routine)))
}

#[cfg(test)]
#[path = "dispatch_cloud_launch_tests.rs"]
mod tests;
