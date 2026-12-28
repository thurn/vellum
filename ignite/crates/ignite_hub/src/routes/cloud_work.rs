//! The work token's routes (see [`super`]): reading any ticket with its attachments, commenting
//! on any ticket, telling any ticket's holder, attaching files to any ticket, changing tickets in
//! a batch, sending the token's ticket's saved work as a git bundle, which the hub's machine
//! pushes to the ticket's saved-work ref, and claiming, landing, releasing and closing the
//! token's ticket (see `dispatch_cloud_work.rs`), and storing the records of the session's own
//! commands.
//!
//! A cloud session is trusted as much as a fleet worker, so its ticket reads and writes reach
//! every ticket and every field, through the private routes' own handlers. The one exception is
//! who holds a ticket (see [`holding_refusal`]): a session works the one ticket it was launched
//! for, and hands that ticket back through the routes that also save its work.
//! A leaked work token is limited by the protections it already has: it expires 24
//! hours after it was minted, it is revoked when its ticket lands, is released or closes (after a
//! landing it can still file tickets and comment on that ticket for 15 minutes), the hub redacts tokens from digests, transcripts and everything a session writes on a ticket, and
//! the cloud listener has body limits and a request rate per token.

use std::sync::atomic::{AtomicU64, Ordering};

use rusqlite::Connection;
use serde_json::json;

use ignite_core::ids::{SessionId, TicketId};
use ignite_core::protocol::cloud::{
    BundleStored, CloudClaim, CloudClose, CloudComment, CloudProgress, CloudRelease,
};
use ignite_core::protocol::hub::{Landed, RecordBatch, protected_ref};
use ignite_core::protocol::tell::{self as shared, CloudTell, CloudTold, TellStore, Told};
use ignite_core::protocol::tickets::{
    BatchRequest, Operation, Status, Ticket, TicketDetail, TicketQuery,
};
use ignite_core::time::Timestamp;
use ignite_core::traits::Error as GitError;
use ignite_store::StoreError;
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::cloud_tokens::{self, Grant};
use ignite_store::hub::{attachments, landing_protection, tickets};

use super::{BundleTarget, CloudFiles, MAX_BUNDLE_BYTES, cloud_writer, failure, redact_text};
use crate::attachments::AttachmentFiles;
use crate::routes::Response;
use crate::routes::attachments::{file_response, store_upload};
use crate::routes::dispatch::{
    CloudWorker, claim_for_cloud, close_for_cloud, land_for_cloud, release_for_cloud,
};
use crate::routes::tickets::apply_batch_as;

/// The most records one request may hold. A command sends its record when it ends, so a batch
/// is one record, or the few a session's daemon queued.
const MAX_RECORDS: usize = 200;

/// The longest comment a cloud session may post, in bytes.
const MAX_COMMENT_BYTES: usize = 64 * 1024;

/// The most comments one session may write on one ticket, and their most bytes in total.
const MAX_SESSION_COMMENTS: u64 = 200;
const MAX_SESSION_COMMENT_BYTES: u64 = 1024 * 1024;

/// Gives each bundle being pushed in this process a distinct file name.
static NEXT_BUNDLE: AtomicU64 = AtomicU64::new(0);

/// `ticket` and its ancestors, nearest first.
fn chain(ticket: &TicketId) -> Vec<TicketId> {
    std::iter::successors(Some(ticket.clone()), TicketId::parent).collect()
}

/// The ticket whose chain the attachment routes read: the one `?ticket=<id>` names, or the
/// token's own.
fn attachment_ticket(
    conn: &Connection,
    grant: &Grant,
    query: &[(String, String)],
) -> Result<TicketId, Response> {
    let Some((_, id)) = query.iter().find(|(key, _)| key == "ticket") else {
        return Ok(grant.ticket.clone());
    };
    match tickets::resolve(conn, id) {
        Ok(Some(resolved)) => Ok(resolved),
        Ok(None) => Err(not_found()),
        Err(error) => Err(failure(500, &error.to_string())),
    }
}

pub(super) fn not_found() -> Response {
    failure(404, "no such ticket")
}

/// `GET /cloud/v1/tickets/<id>`: any ticket, with its comments and attachments, and its history
/// with `?history=1`.
pub(super) fn ticket(
    conn: &Connection,
    id: &str,
    query: &[(String, String)],
    now: Timestamp,
) -> Response {
    let resolved = match tickets::resolve(conn, id) {
        Ok(Some(resolved)) => resolved,
        Ok(None) => return not_found(),
        Err(error) => return failure(500, &error.to_string()),
    };
    let history = query
        .iter()
        .any(|(key, value)| key == "history" && matches!(value.as_str(), "1" | "true"));
    let detail = match tickets::get(conn, resolved.as_str(), true, history, now) {
        Ok(Some(detail)) => detail,
        Ok(None) => return not_found(),
        Err(error) => return failure(500, &error.to_string()),
    };
    let mut value = json!(detail);
    match attachments::list(conn, resolved.as_str()) {
        Ok(attached) if !attached.is_empty() => value["attachments"] = json!(attached),
        Ok(_) => {}
        Err(error) => return failure(500, &error.to_string()),
    }
    Response::json(200, &value)
}

/// `GET /cloud/v1/attachments[?ticket=<id>]`: the attachments of the ticket and its ancestors,
/// nearest ticket first.
pub(super) fn attachments(
    conn: &Connection,
    grant: &Grant,
    query: &[(String, String)],
) -> Response {
    let ticket = match attachment_ticket(conn, grant, query) {
        Ok(ticket) => ticket,
        Err(response) => return response,
    };
    let mut found = Vec::new();
    for id in chain(&ticket) {
        match attachments::list(conn, id.as_str()) {
            Ok(list) => found.extend(list),
            Err(error) => return failure(500, &error.to_string()),
        }
    }
    Response::json(200, &json!(found))
}

/// `GET /cloud/v1/attachments/<name>[?ticket=<id>]`: the file of the nearest ticket in the
/// ticket's chain that has an attachment of that name.
pub(super) fn attachment(
    conn: &Connection,
    grant: &Grant,
    name: &str,
    query: &[(String, String)],
    files: &AttachmentFiles,
) -> Response {
    let ticket = match attachment_ticket(conn, grant, query) {
        Ok(ticket) => ticket,
        Err(response) => return response,
    };
    for id in chain(&ticket) {
        match attachments::get(conn, id.as_str(), name) {
            Ok(Some(found)) if found.removed_at.is_some() => {
                return failure(410, "the file was removed");
            }
            Ok(Some(found)) => return file_response(files, &found.sha256, &found.media_type),
            Ok(None) => {}
            Err(error) => return failure(500, &error.to_string()),
        }
    }
    failure(404, "no such attachment")
}

/// `POST /cloud/v1/attachments[?ticket=<id>&name=<name>&caption=<text>]`: uploads an attachment
/// to the ticket it names, or to the token's own ticket when it names none, applying the private
/// upload route's validation, deduplication, size and storage budget rules.
pub(super) fn upload_attachment(
    conn: &mut Connection,
    grant: &Grant,
    query: &[(String, String)],
    body: &[u8],
    files: &AttachmentFiles,
    now: Timestamp,
) -> Response {
    let target = match attachment_ticket(conn, grant, query) {
        Ok(ticket) => ticket,
        Err(response) => return response,
    };
    let requested_name = query
        .iter()
        .find(|(key, _)| key == "name")
        .map_or("", |(_, value)| value.as_str());
    let caption = query
        .iter()
        .find(|(key, _)| key == "caption")
        .map(|(_, value)| redact_text(value));
    let writer = cloud_writer(grant);
    store_upload(
        conn,
        &target,
        &writer.actor,
        requested_name,
        caption.as_deref(),
        body,
        files,
        now,
    )
}

/// `POST /cloud/v1/comments`: a [`CloudComment`] on the ticket it names, or on the token's own
/// ticket when it names none, applied as the private `POST /batch` applies a comment and
/// answered as that route answers.
pub(super) fn comment(
    conn: &mut Connection,
    grant: &Grant,
    body: &[u8],
    now: Timestamp,
) -> Response {
    let Ok(comment) = serde_json::from_slice::<CloudComment>(body) else {
        return failure(400, "the body must be a comment");
    };
    let text = comment.text.trim();
    if text.is_empty() || text.len() > MAX_COMMENT_BYTES {
        return failure(400, "a comment holds 1 to 65536 bytes");
    }
    let text = redact_text(text);
    let target = match comment.id {
        None => grant.ticket.clone(),
        Some(id) => match tickets::resolve(conn, &id) {
            Ok(Some(resolved)) => resolved,
            Ok(None) => return not_found(),
            Err(error) => return failure(500, &error.to_string()),
        },
    };
    if grant.filing_until.is_some() && target != grant.ticket {
        return super::refused_after_landing(grant);
    }
    match cloud_tokens::session_comments(conn, &target, &grant.session) {
        Ok((count, bytes))
            if count < MAX_SESSION_COMMENTS
                && bytes + text.len() as u64 <= MAX_SESSION_COMMENT_BYTES => {}
        Ok(_) => return failure(507, "the session has written all the comments it may"),
        Err(error) => return failure(500, &error.to_string()),
    }
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![Operation::Comment {
            id: target.as_str().to_owned(),
            text,
        }],
    };
    apply_batch_as(
        conn,
        request,
        &serde_json::Value::Null,
        &cloud_writer(grant),
        now,
        None,
    )
    .unwrap_or_else(|response| response)
}

/// `POST /cloud/v1/tickets`: changes tickets with the body of the private `POST /batch`, applied
/// and answered as that route does, except for the operations [`holding_refusal`] refuses.
/// Anything shaped like a token is redacted from the body first, as from a comment. A session
/// that landed its ticket may only create tickets here ([`only_files`]).
pub(super) fn change_tickets(
    conn: &mut Connection,
    grant: &Grant,
    body: &[u8],
    now: Timestamp,
) -> Response {
    let body = super::redact(body);
    let batch = match serde_json::from_slice::<BatchRequest>(&body) {
        Ok(batch) => batch,
        Err(error) => return failure(400, &format!("the body must be a batch: {error}")),
    };
    if batch.ops.is_empty() {
        return failure(400, "the batch holds no operations");
    }
    if grant.filing_until.is_some() && !batch.ops.iter().all(only_files) {
        return super::refused_after_landing(grant);
    }
    for op in &batch.ops {
        match holding_refusal(conn, grant, op) {
            Ok(None) => {}
            Ok(Some(refusal)) => return failure(400, &refusal),
            Err(error) => return failure(500, &error.to_string()),
        }
    }
    let raw = serde_json::from_slice(&body).unwrap_or(serde_json::Value::Null);
    apply_batch_as(
        conn,
        batch,
        &raw,
        &cloud_writer(grant),
        now,
        Some(&grant.ticket),
    )
    .unwrap_or_else(|response| response)
}

/// Whether `op` files a new ticket that nobody works yet. A create that names an assignee or
/// starts in progress would claim the ticket it makes.
fn only_files(op: &Operation) -> bool {
    matches!(op, Operation::Create { fields, .. }
        if !matches!(fields.assignee, Some(Some(_))) && fields.status != Some(Status::InProgress))
}

/// Why a cloud session may not apply `op`, or `None` when it may. A container has one checkout,
/// so its session takes no second ticket. Its own ticket ends only through the land, release and
/// close routes: closing it or changing its holder in a batch would revoke the work token before
/// the session's work was saved.
fn holding_refusal(
    conn: &Connection,
    grant: &Grant,
    op: &Operation,
) -> Result<Option<String>, StoreError> {
    let (id, ends_own) = match op {
        Operation::Claim { .. } => (None, false),
        Operation::Update {
            id, set: Some(set), ..
        } => {
            if matches!(set.assignee, Some(Some(_))) {
                (None, false)
            } else {
                (Some(id), set.status.is_some() || set.assignee.is_some())
            }
        }
        Operation::Close { id, .. } | Operation::Reopen { id } => (Some(id), true),
        _ => return Ok(None),
    };
    let Some(id) = id else {
        return Ok(Some(format!(
            "a cloud session holds only the ticket it was launched for, {}, and assigns no other",
            grant.ticket
        )));
    };
    if ends_own && tickets::resolve(conn, id)?.as_ref() == Some(&grant.ticket) {
        return Ok(Some(format!(
            "{} is this session's own ticket: end it with `ignite land`, `ignite release` or \
             `ignite close`",
            grant.ticket
        )));
    }
    Ok(None)
}

/// `POST /cloud/v1/tells`: an `ignite tell` from the token's session, made by
/// [`ignite_core::protocol::tell`] as a fleet machine's daemon makes it. The sender does not
/// wait for the holder's daemon to say what an urgent tell did.
pub(super) fn tell(conn: &mut Connection, grant: &Grant, body: &[u8], now: Timestamp) -> Response {
    let body = super::redact(body);
    let Ok(request) = serde_json::from_slice::<CloudTell>(&body) else {
        return failure(400, "the body must be a tell");
    };
    let told = shared::parse(&request.args).and_then(|tell| {
        let mut store = DatabaseStore { conn, grant, now };
        shared::tell(&mut store, Some(grant.session.as_str()), tell)
    });
    let (refused, text) = match told {
        Ok(Told::Refused(text)) => (true, text),
        Ok(Told::Done(text)) => (false, text),
        Ok(Told::Urgent {
            ticket, session, ..
        }) => (
            false,
            format!(
                "told     {ticket} and its session {session}, whose daemon ends the running turn \
                 when it next reads the hub's feed"
            ),
        ),
        Err(GitError::Invalid(message)) => (true, message),
        Err(GitError::NotFound(message)) => return failure(404, &message),
        Err(GitError::Conflict(message)) => return failure(409, &message),
        Err(error) => return failure(500, &error.to_string()),
    };
    Response::json(200, &json!(CloudTold { refused, text }))
}

/// The tickets a cloud session's tell reads and writes: the hub's database, written as the
/// session's machine.
struct DatabaseStore<'a> {
    conn: &'a mut Connection,
    grant: &'a Grant,
    now: Timestamp,
}

fn store_error(error: &StoreError) -> GitError {
    match error {
        StoreError::NotFound(message) => GitError::NotFound(message.clone()),
        StoreError::Rejected(message) => GitError::Invalid(message.clone()),
        other => GitError::Io(other.to_string()),
    }
}

impl TellStore for DatabaseStore<'_> {
    fn ticket(&mut self, id: &TicketId) -> ignite_core::traits::Result<TicketDetail> {
        let resolved = tickets::resolve(self.conn, id.as_str())
            .map_err(|e| store_error(&e))?
            .ok_or_else(|| GitError::NotFound(format!("Ticket {id} not found")))?;
        tickets::get(self.conn, resolved.as_str(), true, false, self.now)
            .map_err(|e| store_error(&e))?
            .ok_or_else(|| GitError::NotFound(format!("Ticket {id} not found")))
    }

    fn in_progress(&mut self) -> ignite_core::traits::Result<Vec<Ticket>> {
        let query = TicketQuery {
            status: Some(Status::InProgress),
            ..TicketQuery::default()
        };
        tickets::list(self.conn, &query, self.now).map_err(|e| store_error(&e))
    }

    fn batch(&mut self, request: &BatchRequest) -> ignite_core::traits::Result<()> {
        let writer = cloud_writer(self.grant);
        match batch::apply(
            self.conn,
            request,
            &writer.actor,
            writer.machine.as_str(),
            self.now,
        ) {
            Ok(BatchOutcome::Applied(_)) => Ok(()),
            Ok(BatchOutcome::Conflict(_)) => Err(GitError::Conflict(
                "the ticket changed while the tell was written".to_owned(),
            )),
            Err(error) => Err(store_error(&error)),
        }
    }
}

/// `PUT /cloud/v1/bundle`: the ticket's saved work as a git bundle, which the hub's machine
/// pushes to the ticket's saved-work ref, since a container may push no ref but a branch. Every
/// bundle counts against [`MAX_BUNDLE_BYTES`], even one git refuses, since its objects may
/// already be in the hub's checkout.
///
/// Only a busy database while the bundle is counted answers the retryable 503
/// ([`Response::busy`]): nothing was counted or pushed yet. Every later failure is a plain error,
/// since the push may already have changed the saved-work ref.
pub(super) fn bundle(
    conn: &Connection,
    grant: &Grant,
    body: &[u8],
    files: &CloudFiles<'_>,
    now: Timestamp,
) -> Response {
    let pushed = push_bundle(conn, grant, body, files, |target| saved_ref(target, grant));
    let saved = match pushed {
        Ok(saved) => saved,
        Err(response) => return response,
    };
    if let Err(error) = cloud_tokens::mark_bundle_pushed(conn, &grant.hash, now) {
        return failure(
            500,
            &format!("pushed the work to {saved}, but did not record it: {error}"),
        );
    }
    let bytes = body.len() as u64;
    Response::json(200, &json!(BundleStored { saved, bytes }))
}

/// `PUT /cloud/v1/protected-commit`: the commit of the ticket's landing that the hub protects from
/// rebase conflicts (`ignite_store::hub::landing_protection`), which the hub's machine pushes to
/// the ticket's protected ref for the other machines to read. It counts as [`bundle`]'s do.
pub(super) fn protected_commit(
    conn: &Connection,
    grant: &Grant,
    body: &[u8],
    files: &CloudFiles<'_>,
) -> Response {
    match push_bundle(conn, grant, body, files, |_| protected_ref(&grant.ticket)) {
        Ok(saved) => {
            let bytes = body.len() as u64;
            Response::json(200, &json!(BundleStored { saved, bytes }))
        }
        Err(response) => response,
    }
}

/// Deletes the protected ref of a cloud session's `ticket`, whose landing has ended. A ref that is
/// left is overwritten by the ticket's next protected landing, so a failure is only logged.
pub(super) fn withdraw_protected(ticket: &TicketId, files: &CloudFiles<'_>) {
    let Some(target) = files.target else { return };
    let name = protected_ref(ticket);
    if let Err(error) = ignite_git::push::delete(&target.repo, &target.remote, &name) {
        eprintln!("ignite: {name} was not deleted from the remote: {error}");
    }
}

/// Counts the git bundle `body` against the session's quota and pushes its one head to the ref
/// `to` names, which is returned.
fn push_bundle(
    conn: &Connection,
    grant: &Grant,
    body: &[u8],
    files: &CloudFiles<'_>,
    to: impl FnOnce(&BundleTarget) -> String,
) -> Result<String, Response> {
    let Some(target) = files.target else {
        return Err(failure(
            503,
            "this hub has no checkout to push bundles from",
        ));
    };
    if body.is_empty() {
        return Err(failure(400, "the body must be a git bundle"));
    }
    match cloud_tokens::add_bundle_bytes(conn, &grant.hash, body.len() as u64, MAX_BUNDLE_BYTES) {
        Ok(true) => {}
        Ok(false) => {
            return Err(failure(
                507,
                "the session has sent all the saved work it may",
            ));
        }
        Err(error) if error.is_busy() => return Err(Response::busy(&error)),
        Err(error) => return Err(failure(500, &error.to_string())),
    }
    std::fs::create_dir_all(files.bundles).map_err(|error| failure(500, &error.to_string()))?;
    let file = files.bundles.join(format!(
        "{}-{}-{}.bundle",
        grant.ticket,
        std::process::id(),
        NEXT_BUNDLE.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&file, body).map_err(|error| failure(500, &error.to_string()))?;
    let name = to(target);
    let push = || ignite_git::bundle::push(&target.repo, &file, &target.remote, &name);
    let mut pushed = push();
    // The session may have rebased onto a commit that this checkout has not fetched yet.
    if matches!(pushed, Err(GitError::Invalid(_)))
        && ignite_git::refs::remote_tip(&target.repo, &target.remote, &target.staging).is_ok()
    {
        pushed = push();
    }
    let _ = std::fs::remove_file(&file);
    match pushed {
        Ok(_) => Ok(name),
        Err(GitError::Invalid(message)) => Err(failure(422, &message)),
        Err(GitError::Unreachable(message)) => Err(failure(502, &message)),
        Err(error) => Err(failure(500, &error.to_string())),
    }
}

/// The saved-work ref the hub pushes the token's bundles to, such as `refs/ignite/tickets/T1`.
fn saved_ref(target: &BundleTarget, grant: &Grant) -> String {
    format!("{}{}", target.saved_prefix, grant.ticket)
}

/// The machine and session the token works as, and its ticket.
fn worker(grant: &Grant) -> CloudWorker {
    let writer = cloud_writer(grant);
    CloudWorker {
        ticket: grant.ticket.clone(),
        machine: writer.machine,
        session: SessionId::new(grant.session.as_str())
            .expect("a cloud session ID makes a valid session ID"),
    }
}

/// `POST /cloud/v1/claim`: claims the token's ticket from the cloud's reservation, in the tree
/// the [`CloudClaim`] names, and answers its brief.
pub(super) fn claim(conn: &mut Connection, grant: &Grant, body: &[u8], now: Timestamp) -> Response {
    let Ok(claim) = serde_json::from_slice::<CloudClaim>(body) else {
        return failure(400, "the body must name a tree");
    };
    let reply = claim_for_cloud(conn, &worker(grant), claim.tree, now);
    if reply.status == 200
        && let Err(error) =
            cloud_tokens::record_executable(conn, grant, claim.executable_commit.as_ref())
    {
        eprintln!("ignite could not record the cloud executable version. {error}");
    }
    reply
}

/// `POST /cloud/v1/landed`: records the landing of the token's ticket.
pub(super) fn landed(
    conn: &mut Connection,
    grant: &Grant,
    body: &[u8],
    files: &CloudFiles<'_>,
    now: Timestamp,
) -> Response {
    let landed = match serde_json::from_slice::<Landed>(body) {
        Ok(landed) => landed,
        Err(error) => return failure(400, &format!("invalid landing: {error}")),
    };
    if let Some(sample) = &landed.cloud_gate
        && !sample.is_valid()
    {
        return failure(400, "invalid cloud gate sample");
    }
    // The landing revokes the token, so the session cannot say afterwards that its landing ended.
    let protected = landing_protection::asked(conn, grant.ticket.as_str()).unwrap_or(false);
    let reply = land_for_cloud(conn, &worker(grant), landed, now, files.test_paths);
    if protected && reply.status == 200 {
        withdraw_protected(&grant.ticket, files);
    }
    reply
}

/// `POST /cloud/v1/release`: gives the token's ticket back as its worker's release, with the
/// saved-work ref as its branch when a bundle was pushed with this token.
pub(super) fn release(
    conn: &mut Connection,
    grant: &Grant,
    body: &[u8],
    files: &CloudFiles<'_>,
    now: Timestamp,
) -> Response {
    let Ok(release) = serde_json::from_slice::<CloudRelease>(body) else {
        return failure(400, "the body must be a release");
    };
    let saved = match (files.target, cloud_tokens::bundle_pushed(conn, &grant.hash)) {
        (_, Err(error)) => return failure(500, &error.to_string()),
        (Some(target), Ok(true)) => Some(saved_ref(target, grant)),
        _ => None,
    };
    release_for_cloud(conn, &worker(grant), release, saved, now)
}

/// `POST /cloud/v1/close`: closes the token's ticket, which needs no landing, as `ignite close`
/// does on a fleet machine.
pub(super) fn close(conn: &mut Connection, grant: &Grant, body: &[u8], now: Timestamp) -> Response {
    let Ok(close) = serde_json::from_slice::<CloudClose>(body) else {
        return failure(400, "the body must be a close");
    };
    close_for_cloud(
        conn,
        &worker(grant),
        &close.ticket,
        close.reason,
        close.replaced_by,
        now,
    )
}

/// `POST /cloud/v1/records`: the records of the session's own commands, stored as the private
/// `POST /records` stores a machine's. Each one is stored under the session's machine
/// (`cloud-<session>`), its session and its ticket, whatever the body says, so a session can
/// only describe its own work. The hub uses records for costs and the efficiency pages, never
/// to decide whether a check passed, so a container may send them.
pub(super) fn records(conn: &mut Connection, grant: &Grant, body: &[u8]) -> Response {
    let Ok(mut batch) = serde_json::from_slice::<RecordBatch>(body) else {
        return failure(400, "the body must be a record batch");
    };
    if batch.records.len() > MAX_RECORDS {
        return failure(413, &format!("a batch holds at most {MAX_RECORDS} records"));
    }
    let machine = cloud_writer(grant).machine;
    let Ok(session) = SessionId::new(grant.session.as_str()) else {
        return failure(500, "the token's session is not a session ID");
    };
    for record in &mut batch.records {
        record.machine = machine.clone();
        record.session = Some(session.clone());
        record.ticket = Some(grant.ticket.clone());
    }
    match ignite_store::hub::records::insert(conn, &batch.records) {
        Ok(ids) => Response::json(200, &json!({ "ids": ids })),
        Err(error) => failure(500, &error.to_string()),
    }
}

/// `POST /cloud/v1/progress`: records that an attached long verb of the token's session still
/// runs, on the work token itself (see `cloud_tokens::record_progress`), stamped with the hub's
/// clock rather than the container's. The cloud launcher counts it as the session's activity.
pub(super) fn progress(conn: &Connection, grant: &Grant, body: &[u8], now: Timestamp) -> Response {
    let Ok(progress) = serde_json::from_slice::<CloudProgress>(body) else {
        return failure(400, "the body must be a progress report");
    };
    if !progress.is_valid() {
        return failure(
            400,
            "the verb must be a short name of letters, digits and -",
        );
    }
    match cloud_tokens::record_progress(
        conn,
        grant,
        &progress.verb,
        progress.executable_commit.as_ref(),
        now,
    ) {
        Ok(true) => Response::json(200, &json!({})),
        Ok(false) => failure(403, "only a work token reports progress"),
        Err(error) if error.is_busy() => Response::busy(&error),
        Err(error) => failure(500, &error.to_string()),
    }
}
