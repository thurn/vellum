//! The fleet and hand-off routes, including reservations, claims and ticket completion.
//! A reservation expires after ten minutes. Only its machine can claim it with its one-time code.

use rusqlite::{Connection, Transaction, TransactionBehavior, params};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use ignite_core::dispatch::label;
use ignite_core::ids::{MachineId, SessionId, TicketId};
use ignite_core::protocol::hub::landing_move::LandingMove;
use ignite_core::protocol::hub::release_queue::{PendingReleasesAsk, ReleaseSettled};
use ignite_core::protocol::hub::{
    AdhocClaim, Claim, Close, FixOutcome, Heartbeat, Landed, LandedReply, MachineFree, Pause,
    SessionTitle, TicketBrief, VersionedHeartbeat,
};
use ignite_core::protocol::tickets::{
    BatchRequest, CLI_LANDING_KEY, CliLanding, Operation, OperationResult, Status, Ticket,
    TicketFields, cli_provider,
};
use ignite_core::time::Timestamp;
use ignite_store::StoreError;
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::fix_outcomes::LandingFix;
use ignite_store::hub::{cloud_tokens, findings, fleet, session_titles, tickets};

use super::{Request, Response};

#[path = "gate_observation.rs"]
mod gate_observation;

#[path = "dispatch_columns.rs"]
mod columns;
use crate::upkeep::regressions;
pub(crate) use columns::{note_history, set_columns};
#[path = "dispatch_adaptive.rs"]
pub mod adaptive;
mod epic_design;

#[path = "dispatch_machines.rs"]
mod machines;

#[path = "dispatch_emergency.rs"]
mod emergency_route;

#[path = "dispatch_families.rs"]
mod families;
pub use families::explicit_check_families;
pub use families::routing::{CLOUD_MACHINE, Routing};
pub use families::{
    FindingRoute, family_products, finding_route, publish as publish_check_families,
    serial_families,
};
pub(crate) use families::{finding_routes, platforms as family_platforms, warm_products};
pub use machines::cloud::CLOUD_MACHINE_PREFIX;
pub use machines::cloud::status as cloud_status;
pub use machines::cloud::{IdleCloud, idle_cloud};

#[path = "dispatch_usage.rs"]
mod usage;

#[path = "dispatch_queue.rs"]
mod queue;
pub(crate) use queue::held::{ShedRight, stall_shed_right};
pub(crate) use queue::shed::stall_shed_candidates;
#[path = "dispatch_slices.rs"]
mod slices;
#[path = "dispatch_stacks.rs"]
mod stacks;

#[path = "dispatch_mix.rs"]
mod mix;

#[path = "dispatch_placement.rs"]
mod placement;

#[path = "dispatch_speed.rs"]
mod speed;

#[path = "dispatch_releases.rs"]
mod releasing;

#[path = "dispatch_cloud_launch.rs"]
pub mod cloud_launch;

#[path = "dispatch_cloud_manual.rs"]
pub mod cloud_manual;
#[path = "dispatch_cloud_refusals.rs"]
mod cloud_refusals;

#[path = "dispatch_landing_move.rs"]
mod landing_move;

#[path = "dispatch_closing.rs"]
pub(crate) mod closing;

#[path = "dispatch_release_queue.rs"]
mod release_queue;

#[path = "dispatch_cloud_work.rs"]
pub mod cloud_work;
use closing::{closing, repeat, retire_deleted, settle, switch_on_fixed};
pub use cloud_work::{
    CloudWorker, claim_for_cloud, close_for_cloud, land_for_cloud, release_for_cloud,
};
use releasing::free_worker;
pub(crate) use releasing::is_landing_retry;

pub(crate) use queue::saved_work;
pub use queue::{
    crate_directories, edit_crates, named_files, named_files_in_repository, placeable,
    resolve_named_file, ticket_needs, view,
};

/// The label on a ticket filed by `ignite start "<summary>"`.
const ADHOC: &str = "adhoc";

/// The ticket metadata key holding the branch on the remote where a release saved the ticket's
/// work, until the ticket lands or closes.
pub const SAVED_BRANCH: &str = "saved_branch";

/// The ticket metadata key holding the paths the work on [`SAVED_BRANCH`] changes, as a JSON
/// list. Cloud dispatch checks them against `[pool.cloud] refuse_paths` as it checks the paths
/// the ticket's text names. They are cleared with the branch.
pub const SAVED_FILES: &str = "saved_files";

pub use ignite_store::hub::meta::HUB_VERSION;

/// The response if this module owns the request's path.
pub fn handle(
    conn: &mut Connection,
    request: &Request,
    now: Timestamp,
    test_paths: &[String],
) -> Option<Response> {
    handle_with_staging(conn, request, None, now, test_paths)
}

/// Like [`handle`], also checking `staging` for already-landed commits before a stop releases a
/// cloud session's claim.
pub fn handle_with_staging(
    conn: &mut Connection,
    request: &Request,
    staging: Option<&crate::staging_landings::StagingRepo>,
    now: Timestamp,
    test_paths: &[String],
) -> Option<Response> {
    let writes = match request.path.as_str() {
        // A machine registering for the first time has no token yet; registration is how it
        // gets one. One that already has a token must present it (see `register`).
        "/machines/register" => false,
        "/machines/heartbeat"
        | "/next"
        | "/reservations/refuse"
        | "/claims"
        | "/stacks"
        | "/gate/failures"
        | "/landed"
        | "/release"
        | "/release/recover"
        | "/landing/move"
        | "/releases/pending"
        | "/releases/settled"
        | "/close"
        | "/pause"
        | "/shed"
        | "/stop"
        | "/shed/done"
        | "/session-titles"
        | "/emergency" => true,
        _ => return None,
    };
    if request.method != "POST" {
        return Some(failure(405, &format!("use POST for {}", request.path)));
    }
    if writes && request.writer.is_none() {
        return Some(failure(401, "writes need a registered machine's token"));
    }
    Some(route(conn, request, staging, now, test_paths).unwrap_or_else(|response| response))
}

/// The ticket's ID, whichever form it was named in: with or without the leading `T`, or by an
/// alias, as `GET /tickets/<name>` accepts. 404 for a name that is no ticket.
fn canonical(conn: &Connection, name: &TicketId) -> Result<TicketId, Response> {
    tickets::resolve(conn, name.as_str())
        .map_err(|e| store_failure(&e))?
        .ok_or_else(|| failure(404, &format!("Unknown ticket {name}")))
}

/// 403 unless the machine a request names in its body is the machine whose token signed it, so
/// that one machine cannot claim, or act, as another.
fn same_machine(request: &Request, named: &MachineId) -> Result<(), Response> {
    match &request.writer {
        Some(writer) if &writer.machine == named => Ok(()),
        _ => Err(failure(
            403,
            &format!("this token does not belong to machine {named}"),
        )),
    }
}

/// Records the Ignite commit the hub runs, for heartbeat replies.
pub fn set_hub_version(conn: &Connection, version: &str) -> Result<(), StoreError> {
    conn.execute(
        "INSERT INTO meta (key, value) VALUES (?1, ?2) \
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![HUB_VERSION, version],
    )?;
    Ok(())
}

type Answer = Result<Response, Response>;

fn route(
    conn: &mut Connection,
    request: &Request,
    staging: Option<&crate::staging_landings::StagingRepo>,
    now: Timestamp,
    test_paths: &[String],
) -> Answer {
    match request.path.as_str() {
        "/machines/register" => machines::register(conn, request, &body(request)?, now),
        "/session-titles" => {
            let parsed: SessionTitle = body(request)?;
            same_machine(request, &parsed.machine)?;
            session_titles::record(conn, parsed.session.as_str(), &parsed.title, now)
                .map_err(|e| store_failure(&e))?;
            Ok(Response::json(200, &json!({})))
        }
        "/machines/heartbeat" => {
            let parsed: VersionedHeartbeat<Heartbeat> = body(request)?;
            same_machine(request, &parsed.heartbeat.machine)?;
            machines::heartbeat(conn, &parsed, now)
        }
        "/next" => {
            let parsed: MachineFree = body(request)?;
            same_machine(request, &parsed.machine)?;
            machines::next(conn, &parsed, now)
        }
        "/reservations/refuse" => machines::refuse_reservation(conn, request, &body(request)?),
        "/stacks" => stacks::route(conn, request, now),
        "/claims" => {
            let value: Value = body(request)?;
            if value.get("summary").is_some() {
                let adhoc_claim: AdhocClaim = parse(value)?;
                same_machine(request, &adhoc_claim.machine)?;
                adhoc(conn, &adhoc_claim, now)
            } else {
                let accepts = value
                    .get("accept_bundle")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let mut ticket_claim: Claim = parse(value)?;
                same_machine(request, &ticket_claim.machine)?;
                ticket_claim.ticket = canonical(conn, &ticket_claim.ticket)?;
                claim_reserved(
                    conn,
                    &ticket_claim,
                    ticket_claim.machine.as_str(),
                    now,
                    accepts,
                )
            }
        }
        "/gate/failures" => gate_observation::record(conn, request),
        "/landed" => {
            let mut parsed: Landed = body(request)?;
            same_machine(request, &parsed.machine)?;
            parsed.ticket = canonical(conn, &parsed.ticket)?;
            // Only cloud workers need the hub to publish releases or save a gate at close.
            parsed.release = None;
            parsed.cloud_gate = None;
            landed(conn, &parsed, now, test_paths)
        }
        "/release" | "/release/recover" => releasing::route(conn, request, now),
        "/landing/move" => {
            let mut parsed: LandingMove = body(request)?;
            same_machine(request, &parsed.machine)?;
            parsed.ticket = canonical(conn, &parsed.ticket)?;
            landing_move::route(conn, &parsed, now)
        }
        "/releases/pending" => {
            let parsed: PendingReleasesAsk = body(request)?;
            same_machine(request, &parsed.machine)?;
            release_queue::pending(conn)
        }
        "/releases/settled" => {
            let mut parsed: ReleaseSettled = body(request)?;
            same_machine(request, &parsed.machine)?;
            parsed.ticket = canonical(conn, &parsed.ticket)?;
            release_queue::settled(conn, &parsed, now)
        }
        "/close" => {
            let mut parsed: Close = body(request)?;
            same_machine(request, &parsed.machine)?;
            parsed.ticket = canonical(conn, &parsed.ticket)?;
            close(conn, &parsed, now)
        }
        "/pause" => {
            // Any machine may pause every machine, as `ignite pool pause --all` does, but only
            // a machine itself may pause or resume it alone.
            let parsed: Pause = body(request)?;
            if let Some(machine) = &parsed.machine {
                same_machine(request, machine)?;
            }
            machines::pause(conn, &parsed, request, now)
        }
        "/emergency" => emergency_route::change(conn, request, now),
        // Any machine may order another to shed, as `ignite pool shed --machine` does.
        "/shed" => machines::sheds::order(conn, &body(request)?),
        // Any machine may order a worker on another stopped, as `ignite pool stop` does.
        "/stop" => machines::sheds::stop(conn, body(request)?, staging, now),
        "/shed/done" => machines::sheds::record(conn, request, &body(request)?, now),
        other => Err(failure(404, &format!("no route {other}"))),
    }
}

/// Claim of a ticket whose reservation was made for the machine `reserved_for`, which is
/// the claiming machine except for a cloud session: the hub reserves cloud work for the
/// pseudo-machine `cloud`, and the session claims it as `cloud-<session>`.
fn claim_reserved(
    conn: &mut Connection,
    claim: &Claim,
    reserved_for: &str,
    now: Timestamp,
    accepts: bool,
) -> Answer {
    let id = claim.ticket.as_str();
    let offer = accepts
        .then(|| queue::bundle::propose(conn, claim, now))
        .transpose()
        .map_err(|e| store_failure(&e))?
        .flatten();
    let mut tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(sql_failure)?;
    fleet::lapse(&tx, now).map_err(|e| store_failure(&e))?;
    let ticket = load(&tx, id)?;
    if ticket.status == Status::Closed {
        return Err(conflict(&format!("{id} is closed"), Some(&ticket)));
    }
    if ticket.status == Status::InProgress
        && ticket.assignee.as_deref() == Some(claim.session.as_str())
    {
        // A retry after a lost reply: the first claim already succeeded and took the
        // reservation, so answer as it did.
        let brief = brief(&tx, id)?;
        if !brief.companions.is_empty()
            && (!accepts
                || ticket.tree.as_ref() != Some(&claim.tree)
                || ticket.machine.as_ref() != Some(&claim.machine))
        {
            return Err(conflict(
                "The current bundle requires its original worker checkout",
                None,
            ));
        }
        tx.commit().map_err(sql_failure)?;
        return Ok(Response::json(200, &json!(brief)));
    }
    if ticket.assignee.is_none()
        && let Some(passing) = regressions::passing(&tx, &ticket).map_err(|e| store_failure(&e))?
    {
        passing
            .close(&mut tx, &ticket, now)
            .map_err(|e| store_failure(&e))?;
        let closed = load(&tx, id)?;
        tx.commit().map_err(sql_failure)?;
        return Err(conflict(&format!("{id} is closed"), Some(&closed)));
    }
    let reservation = fleet::reservation_of(&tx, id).map_err(|e| store_failure(&e))?;
    let refused = match (&reservation, &claim.code) {
        (Some((machine, code, _)), Some(sent)) => {
            (machine != reserved_for || code != sent).then_some("is reserved under another code")
        }
        (Some(_), None) => Some(
            "is reserved for a worker that is starting; nobody else can claim it, so take another ticket",
        ),
        (None, Some(_)) => Some("has no live reservation with that code"),
        (None, None) => None,
    };
    if let Some(refused) = refused {
        return Err(conflict(&format!("{id} {refused}"), Some(&ticket)));
    }
    slices::assign(&tx, claim, offer, accepts, now)?;
    // A batch claim without a reservation code cannot take a live reservation.
    // Consume the validated reservation here, in the same transaction as the claim.
    let provider = if let Some((_, _, provider)) = reservation {
        fleet::release_reservation(&tx, id).map_err(|e| store_failure(&e))?;
        provider
    } else {
        None
    };
    let ops = crate::upkeep::culprit_affinity::claim(&tx, &ticket, claim.machine.as_str())
        .map_err(|e| store_failure(&e))?;
    apply_in(&mut tx, ops, &claim.session, &claim.machine, now)?;
    let brief = take(&tx, claim, provider.as_deref(), now)?;
    tx.commit().map_err(sql_failure)?;
    Ok(Response::json(200, &json!(brief)))
}

/// Files a ticket from the summary, labelled `adhoc`, and claims it in the same transaction.
fn adhoc(conn: &mut Connection, request: &AdhocClaim, now: Timestamp) -> Answer {
    let fields = TicketFields {
        title: Some(request.summary.clone()),
        labels: Some(vec![ADHOC.to_owned()]),
        ..TicketFields::default()
    };
    let ops = vec![
        Operation::Create {
            fields,
            parent: None,
            deps: Vec::new(),
            request_key: None,
        },
        Operation::Claim { id: "$0".into() },
    ];
    let mut tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(sql_failure)?;
    let results = apply_in(&mut tx, ops, &request.session, &request.machine, now)?;
    let claim = Claim {
        ticket: results[0].id.clone(),
        machine: request.machine.clone(),
        session: request.session.clone(),
        tree: request.tree.clone(),
        code: None,
    };
    let brief = take(&tx, &claim, None, now)?;
    tx.commit().map_err(sql_failure)?;
    Ok(Response::json(200, &json!(brief)))
}

/// Records the session and tree working the ticket and returns its brief in the claim's
/// transaction.
fn take(
    tx: &Connection,
    claim: &Claim,
    provider: Option<&str>,
    now: Timestamp,
) -> Result<TicketBrief, Response> {
    let id = claim.ticket.as_str();
    // A CLI slot can resume only its one ticket. Desktop sessions can work from several trees.
    if claim.session.is_cli()
        && tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM tickets
                 WHERE status = 'in_progress' AND assignee = ?1 AND id != ?2)",
                params![claim.session.as_str(), id],
                |row| row.get::<_, bool>(0),
            )
            .map_err(sql_failure)?
    {
        return Err(conflict(
            "This CLI session already holds another ticket",
            None,
        ));
    }
    set_columns(
        tx,
        id,
        claim.session.as_str(),
        &[
            ("session", Value::from(claim.session.as_str())),
            ("tree", Value::from(claim.tree.as_str())),
            ("provider", json!(provider)),
        ],
        now,
    )
    .map_err(|e| store_failure(&e))?;
    brief(tx, id)
}

use slices::brief;

/// The landing, its gate sample, ticket closure and successor reservation commit together.
/// A retry returns any live reservation without disturbing the worker's next assignment.
pub(crate) fn landed(
    conn: &mut Connection,
    landed: &Landed,
    now: Timestamp,
    test_paths: &[String],
) -> Answer {
    use ignite_store::hub::candidate_round;
    let id = landed.ticket.as_str();
    let mut tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(sql_failure)?;
    let ticket = load(&tx, id)?;
    if let Some(reply) = repeat(&tx, &ticket, landed, now)? {
        return Ok(reply);
    }
    holds(&ticket, &landed.session)?;
    cloud_work::record_gate(&tx, landed, &ticket)?;
    let provider: Option<String> = tx
        .query_row("SELECT provider FROM tickets WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .map_err(sql_failure)?;
    fleet::lapse(&tx, now).map_err(|e| store_failure(&e))?;
    let prior_commits = ticket.landed.map_or_else(Vec::new, |work| work.commits);
    let mut metadata = ticket.metadata;
    if let Some(app) = cli_provider(&landed.session) {
        metadata.insert(
            CLI_LANDING_KEY.to_owned(),
            json!(CliLanding {
                machine: landed.machine.clone(),
                provider: provider.as_deref().unwrap_or(app).to_owned(),
            }),
        );
    } else {
        metadata.remove(CLI_LANDING_KEY);
    }
    let primary = slices::complete(&mut tx, landed, now, test_paths)?;
    let work = serde_json::to_value(&primary).map_err(|e| failure(500, &e.to_string()))?;
    set_columns(
        &tx,
        id,
        landed.session.as_str(),
        &[
            ("landed", work),
            ("landed_at", json!(now)),
            ("metadata", json!(metadata)),
            ("provider", Value::Null),
        ],
        now,
    )
    .map_err(|e| store_failure(&e))?;
    ignite_store::hub::landing_protection::forget(&tx, id).map_err(|e| store_failure(&e))?;
    let fix = LandingFix {
        gate: LandingFix::gate_outcomes(&tx, landed, test_paths).map_err(|e| store_failure(&e))?,
        outcome: FixOutcome::classify(
            &primary.files,
            test_paths,
            &landed.harness_files,
            &landed.test_only_files,
        ),
        commit: primary.commits.last().cloned(),
        prior_commits,
    };
    retire_deleted(&mut tx, landed, now)?;
    switch_on_fixed(&tx, landed, now)?;
    settle(&mut tx, landed, now, &fix)?;
    release_queue::queue(&mut tx, landed, now)?;
    let transferred = stacks::finish(&mut tx, landed, now, provider.as_deref())?;
    let ticket = load(&tx, id)?;
    if let Some(commit) = landed.work.commits.last() {
        let repair = ticket
            .labels
            .iter()
            .any(|l| l == "regression" || l == ignite_core::protocol::tickets::JUSTICIAR_LABEL);
        let witnesses = &landed.work.displaced_catches;
        candidate_round::accept(&tx, commit, now, repair)
            .and_then(|()| candidate_round::accept_catches(&tx, commit, witnesses, now))
            .map_err(|e| store_failure(&e))?;
        if repair {
            ignite_store::hub::tips::allow_newer_candidate(&tx, commit.as_str())
                .map_err(|e| store_failure(&e))?;
        }
    }
    let lane = label(&ticket.labels, "lane:").filter(|_| !transferred && !landed.defer_successor);
    let next = match lane {
        Some(lane) => queue::chain_next(
            &tx,
            lane,
            &landed.machine,
            &landed.session,
            provider.as_deref(),
            now,
            landed.pressure.as_ref(),
        )
        .map_err(|e| store_failure(&e))?,
        None => None,
    };
    if let Some(reservation) = &next {
        fleet::link_landing(&tx, reservation.ticket.as_str(), id).map_err(|e| store_failure(&e))?;
    }
    tx.commit().map_err(sql_failure)?;
    Ok(Response::json(200, &json!(LandedReply { next })))
}

fn close_after_landing(
    tx: &mut Transaction,
    landed: &Landed,
    now: Timestamp,
    fix: &LandingFix,
) -> Result<(), Response> {
    let id = landed.ticket.as_str();
    let reason = landed.work.note.lines().next().unwrap_or("").trim();
    let reason = if reason.is_empty() { "landed" } else { reason };
    let token = cloud_tokens::live_work_token(tx, &landed.ticket, landed.session.as_str())
        .map_err(|e| store_failure(&e))?;
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops: closing(&load(tx, id)?, reason),
    };
    batch_result(batch::apply_landing_in(
        tx,
        &request,
        landed.session.as_str(),
        landed.machine.as_str(),
        now,
        (id, fix),
    ))?;
    if let Some(token) = token {
        cloud_tokens::note_landing(tx, &token, now).map_err(|e| store_failure(&e))?;
    }
    Ok(())
}

/// Closes a ticket that needs no landing (`ignite close`) and frees its worker, in one
/// transaction. A repeat of a close that already happened answers as the first did, and
/// completes whatever an interrupted first one left undone.
fn close(conn: &mut Connection, close: &Close, now: Timestamp) -> Answer {
    let id = close.ticket.as_str();
    let mut tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(sql_failure)?;
    let ticket = load(&tx, id)?;
    if !(ticket.status == Status::Closed && ticket.session.as_ref() == Some(&close.session)) {
        closing::guard_close(&tx, &ticket, close)?;
        slices::refuse_companion(&tx, id)?;
        stacks::release(&tx, &ticket, now)?;
        slices::release(&tx, id, close.session.as_str(), now)?;
        if let Some(refusal) = regressions::worker_close_refusal(&tx, id, close.machine.as_str())
            .map_err(|e| store_failure(&e))?
        {
            return Err(conflict(&refusal, Some(&ticket)));
        }
        let reason = close.reason.trim();
        let reason = if reason.is_empty() { "closed" } else { reason };
        set_columns(
            &tx,
            id,
            close.session.as_str(),
            &[("provider", Value::Null)],
            now,
        )
        .map_err(|e| store_failure(&e))?;
        apply_in(
            &mut tx,
            closing(&ticket, reason),
            &close.session,
            &close.machine,
            now,
        )?;
        if let Some(passing) = regressions::passing(&tx, &ticket).map_err(|e| store_failure(&e))? {
            passing.mark_fixed(&tx).map_err(|e| store_failure(&e))?;
        }
    }
    free_worker(&tx, &close.machine, &close.session, None, None)?;
    findings::close_ticket(&tx, id, now).map_err(|e| store_failure(&e))?;
    tx.commit().map_err(sql_failure)?;
    Ok(done())
}

/// 409 unless `session` holds the open ticket: the claim was lost to another session, or the
/// ticket was released or closed meanwhile.
fn holds(ticket: &Ticket, session: &SessionId) -> Result<(), Response> {
    if ticket.status != Status::Closed && ticket.assignee.as_deref() == Some(session.as_str()) {
        return Ok(());
    }
    Err(conflict(
        &format!("{} is not held by {session}", ticket.id),
        Some(ticket),
    ))
}

/// Applies a batch as `session` on `machine` inside a transaction the caller holds, mapping a
/// conflict to 409 and an unknown ticket to 404. A failure leaves the batch undone and
/// the caller drops the transaction.
fn apply_in(
    tx: &mut Transaction,
    ops: Vec<Operation>,
    session: &SessionId,
    machine: &MachineId,
    now: Timestamp,
) -> Result<Vec<OperationResult>, Response> {
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops,
    };
    batch_result(batch::apply_in(
        tx,
        &request,
        session.as_str(),
        machine.as_str(),
        now,
    ))
}

fn batch_result(
    result: Result<BatchOutcome, StoreError>,
) -> Result<Vec<OperationResult>, Response> {
    match result {
        Ok(BatchOutcome::Applied(reply)) => Ok(reply.results),
        Ok(BatchOutcome::Conflict(found)) => Err(conflict(
            "another session holds the ticket",
            found.current.as_ref(),
        )),
        Err(StoreError::NotFound(message)) => Err(failure(404, &message)),
        Err(StoreError::Rejected(message)) => Err(failure(400, &message)),
        Err(other) => Err(store_failure(&other)),
    }
}

fn load(conn: &Connection, id: &str) -> Result<Ticket, Response> {
    tickets::load(conn, id)
        .map_err(|e| store_failure(&e))?
        .ok_or_else(|| failure(404, &format!("Unknown ticket {id}")))
}

fn conflict(message: &str, current: Option<&Ticket>) -> Response {
    Response::json(409, &json!({ "error": message, "current": current }))
}

fn done() -> Response {
    Response::json(200, &json!({ "ok": true }))
}

fn failure(status: u16, message: &str) -> Response {
    Response::json(status, &json!({ "error": message }))
}

/// A busy database answers 503 [`Response::busy`]. A cloud session sends its claim again on
/// that answer: the claim's checks and writes are one transaction ([`claim_reserved`]), which a
/// busy statement rolls back, and a repeated claim by the same session answers its brief again.
fn store_failure(error: &StoreError) -> Response {
    if error.is_busy() {
        return Response::busy(error);
    }
    failure(500, &error.to_string())
}

#[allow(clippy::needless_pass_by_value)]
fn sql_failure(error: rusqlite::Error) -> Response {
    store_failure(&StoreError::Sqlite(error))
}

fn body<T: DeserializeOwned>(request: &Request) -> Result<T, Response> {
    serde_json::from_slice(&request.body)
        .map_err(|error| failure(400, &format!("bad request body: {error}")))
}

fn parse<T: DeserializeOwned>(value: Value) -> Result<T, Response> {
    serde_json::from_value(value)
        .map_err(|error| failure(400, &format!("bad request body: {error}")))
}

#[cfg(test)]
#[path = "dispatch_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "dispatch_settle_tests.rs"]
mod settle_tests;

#[cfg(test)]
#[path = "dispatch_security_tests.rs"]
mod security_tests;

#[cfg(test)]
#[path = "dispatch_allocation_tests.rs"]
mod allocation_tests;

#[cfg(test)]
#[path = "dispatch_hardening_tests.rs"]
mod hardening_tests;

#[cfg(test)]
#[path = "dispatch_pressure_tests.rs"]
mod pressure_tests;

#[cfg(test)]
#[path = "dispatch_emergency_tests.rs"]
mod emergency_tests;

#[cfg(test)]
#[path = "dispatch_cloud_tests.rs"]
mod cloud_tests;

#[cfg(test)]
#[path = "dispatch_reservation_tests.rs"]
mod reservation_tests;

#[cfg(test)]
#[path = "dispatch_pins_tests.rs"]
mod pins_tests;

#[cfg(test)]
#[path = "dispatch_release_count_tests.rs"]
mod release_count_tests;
#[cfg(test)]
#[path = "dispatch_shed_tests.rs"]
mod shed_tests;

#[cfg(test)]
#[path = "dispatch_usage_tests.rs"]
mod usage_tests;

#[cfg(test)]
#[path = "dispatch_mix_tests.rs"]
mod mix_tests;

#[cfg(test)]
#[path = "dispatch_placement_tests.rs"]
mod placement_tests;

#[cfg(test)]
#[path = "dispatch_speed_tests.rs"]
mod speed_tests;

#[cfg(test)]
#[path = "dispatch_search_tests.rs"]
mod search_tests;

#[cfg(test)]
#[path = "dispatch_fix_outcomes_tests.rs"]
mod fix_outcomes_tests;

#[cfg(test)]
#[path = "dispatch_switch_on_tests.rs"]
mod switch_on_tests;

#[cfg(test)]
#[path = "dispatch_snapshot_tests.rs"]
mod snapshot_tests;
