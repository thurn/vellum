//! How the cloud listener answers a request (see `routes::cloud` for the routes).
//!
//! In order: a request outside the allowlist answers 404 before anything else; the token is
//! checked before the body is read (401 with no detail); a token that sends more than its rate
//! answers 429; a body over its limit answers 413 unread. The transcript's body is streamed to
//! its file instead of read into memory.
//!
//! The exchange and the setup reports, the routes without a token, have no rate of their own. A rate shared by every
//! client would let anyone use it up and keep real sessions from trading their codes, and the
//! relay's connection cap and [`MAX_EXCHANGE_BODY`] already bound what one costs. A code
//! has 128 random bits, so guessing one is not a concern.

use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use ignite_core::config::Delegate;
use ignite_core::protocol::attachments::MAX_ATTACHMENT_BYTES;
use ignite_core::protocol::cloud::CloudRouteKind;
use ignite_core::time::Timestamp;

use super::{Shared, caught, failure};
use crate::routes::Response;
use crate::routes::cloud::{
    self, BundleTarget, CloudCall, CloudFiles, MAX_CLOUD_BODY, MAX_EXCHANGE_BODY,
    MAX_TRANSCRIPT_BYTES,
};
use crate::upkeep::cloud_transcripts;

/// The most requests one token may send in [`RATE_WINDOW_MS`].
pub const TOKEN_RATE: u32 = 120;

/// The window the rates count requests in.
const RATE_WINDOW_MS: i64 = 60_000;

/// A machine whose daemon reported to the hub within this many seconds counts as running when a
/// refused delegate request lists the versions the daemons run.
const DAEMON_SEEN_WITHIN_S: f64 = 600.0;

/// The most concurrent `PUT /cloud/v1/transcript` uploads the cloud listener streams at once.
/// Transcripts are multi-megabyte bodies uploaded over the internet on hook stops; capping them
/// leaves the rest of `MAX_CLOUD_THREADS` and the uplink free for landing requests.
pub const MAX_TRANSCRIPT_UPLOADS: usize = 4;

/// The cloud listener's own state.
pub(super) struct CloudState {
    rates: RateLimit,
    /// Concurrent `PUT /cloud/v1/transcript` uploads currently streaming.
    transcript_uploads: AtomicUsize,
    /// The cloud sessions' transcripts, beside the database.
    transcripts: PathBuf,
    /// Bundles being pushed, beside the database.
    bundles: PathBuf,
    target: Option<BundleTarget>,
}

impl CloudState {
    pub(super) fn beside(database: &std::path::Path, target: Option<BundleTarget>) -> CloudState {
        let dir = database
            .parent()
            .map_or_else(PathBuf::new, std::path::Path::to_path_buf);
        CloudState {
            rates: RateLimit::default(),
            transcript_uploads: AtomicUsize::new(0),
            transcripts: dir.join(cloud_transcripts::DIR),
            bundles: dir.join("cloud-bundles"),
            target,
        }
    }

    fn acquire_transcript_slot(&self) -> Option<TranscriptSlot<'_>> {
        let mut current = self.transcript_uploads.load(Ordering::Acquire);
        loop {
            if current >= MAX_TRANSCRIPT_UPLOADS {
                return None;
            }
            match self.transcript_uploads.compare_exchange_weak(
                current,
                current + 1,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => return Some(TranscriptSlot(&self.transcript_uploads)),
                Err(actual) => current = actual,
            }
        }
    }
}

struct TranscriptSlot<'a>(&'a AtomicUsize);

impl Drop for TranscriptSlot<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Release);
    }
}

/// The daemons a refused delegate request names (see [`DAEMON_SEEN_WITHIN_S`]), then returns the
/// connection. The delegation routes keep their state in memory, and a read may wait for a
/// result, so the connection must go back first; only a submitted request needs the database.
fn daemons_then_give_back(
    shared: &Shared,
    conn: rusqlite::Connection,
    kind: CloudRouteKind,
    now: Timestamp,
) -> Vec<crate::delegations::Daemon> {
    let daemons = if kind == CloudRouteKind::SubmitDelegation {
        crate::routes::versions::running_daemons(&conn, now, DAEMON_SEEN_WITHIN_S)
    } else {
        Vec::new()
    };
    shared.give_back(conn);
    daemons
}

/// The delegates the hub's `ignite.toml` declares.
fn declared_delegates(shared: &Shared) -> Option<&BTreeMap<String, Delegate>> {
    shared
        .worker_pool
        .cloud
        .as_ref()
        .map(|cloud| &cloud.delegates)
}

pub(super) fn respond(
    shared: &Shared,
    http: &mut tiny_http::Request,
    path: &str,
    query: &str,
    now: Timestamp,
) -> Response {
    let method = http.method().as_str().to_owned();
    let Some(route) = cloud::route_of(&method, path) else {
        return cloud::unknown();
    };
    let authorization = http
        .headers()
        .iter()
        .find(|h| h.field.equiv("authorization"))
        .map(|h| h.value.as_str().to_owned());
    let conn = match shared.connection() {
        Ok(conn) => conn,
        Err(response) => return response,
    };
    let grant = match cloud::authorize(&conn, route, authorization.as_deref(), now) {
        Ok(grant) => grant,
        Err(response) => {
            shared.give_back(conn);
            return response;
        }
    };
    if let Some(grant) = &grant
        && !shared.cloud.rates.allow(&grant.hash, TOKEN_RATE, now)
    {
        shared.give_back(conn);
        return failure(429, "too many requests");
    }
    if let Some(grant) = &grant
        && matches!(
            route.kind,
            CloudRouteKind::SubmitDelegation | CloudRouteKind::ReadDelegation
        )
    {
        let daemons = daemons_then_give_back(shared, conn, route.kind, now);
        let limit = cloud::cloud_delegation::MAX_REQUEST_BODY;
        let mut body = Vec::new();
        let read = http.as_reader().take(limit + 1).read_to_end(&mut body);
        if read.is_err() || body.len() as u64 > limit {
            return failure(413, "the request body is too large or was cut off");
        }
        let query = super::parse_query(query);
        let rest = cloud::rest_of(path);
        let delegations = &shared.delegations;
        let asker = cloud::cloud_delegation::Asker {
            grant,
            daemons: &daemons,
            delegates: declared_delegates(shared),
        };
        let response =
            cloud::cloud_delegation::cloud(delegations, &asker, &method, rest, &query, &body, now);
        if method != "GET" {
            crate::routes::feed::notify();
        }
        return response;
    }
    let state = &shared.cloud;
    let files = CloudFiles {
        attachments: &shared.attachments,
        transcripts: &state.transcripts,
        bundles: &state.bundles,
        target: state.target.as_ref(),
        test_paths: &shared.test_paths,
    };
    let limit = body_limit(route.kind);
    if http
        .body_length()
        .is_some_and(|length| length as u64 > limit)
    {
        shared.give_back(conn);
        return failure(413, "the request body is too large");
    }
    if let (Some(grant), CloudRouteKind::Transcript) = (&grant, route.kind) {
        return handle_transcript(shared, conn, grant, http, &files);
    }
    let Some((conn, body)) = read_body(shared, conn, http, route.kind, limit) else {
        return failure(413, "the request body is too large or was cut off");
    };
    let conn = match conn {
        Ok(conn) => conn,
        Err(response) => return response,
    };
    let query = super::parse_query(query);
    let call = CloudCall {
        route,
        path: cloud::rest_of(path),
        query: &query,
        grant: grant.as_ref(),
        body: &body,
    };
    let (response, conn) = caught(conn, |conn| cloud::handle(conn, &call, &files, now));
    match conn {
        Some(conn) => shared.give_back(conn),
        None => shared.discard(),
    }
    if method != "GET" {
        crate::routes::feed::notify();
    }
    response
}

fn handle_transcript(
    shared: &Shared,
    conn: rusqlite::Connection,
    grant: &ignite_store::hub::cloud_tokens::Grant,
    http: &mut tiny_http::Request,
    files: &CloudFiles<'_>,
) -> Response {
    // Streaming a transcript never touches the database; return the connection first so slow
    // uploads cannot hold SQLite pool slots, and cap concurrent uploads so they cannot crowd
    // out landing requests.
    shared.give_back(conn);
    let Some(_slot) = shared.cloud.acquire_transcript_slot() else {
        return Response::json(
            503,
            &serde_json::json!({
                "error": "too many transcript uploads in flight",
                "retryable": true,
            }),
        );
    };
    let response = cloud::store_transcript(grant, http.as_reader(), files);
    crate::routes::feed::notify();
    response
}

/// Reads the request body up to `limit`, releasing `conn` while reading large network bodies so
/// a slow upload does not hold a SQLite pool slot. Returns `None` if the body exceeds `limit`.
fn read_body(
    shared: &Shared,
    conn: rusqlite::Connection,
    http: &mut tiny_http::Request,
    kind: CloudRouteKind,
    limit: u64,
) -> Option<(Result<rusqlite::Connection, Response>, Vec<u8>)> {
    let release_for_read = matches!(
        kind,
        CloudRouteKind::LookupResults | CloudRouteKind::Bundle | CloudRouteKind::UploadAttachment
    );
    let conn = if release_for_read {
        shared.give_back(conn);
        None
    } else {
        Some(conn)
    };
    let mut body = Vec::new();
    let read = http.as_reader().take(limit + 1).read_to_end(&mut body);
    if read.is_err() || body.len() as u64 > limit {
        if let Some(conn) = conn {
            shared.give_back(conn);
        }
        return None;
    }
    let conn = match conn {
        Some(conn) => Ok(conn),
        None => shared.connection(),
    };
    Some((conn, body))
}

fn body_limit(kind: CloudRouteKind) -> u64 {
    match kind {
        CloudRouteKind::Transcript => MAX_TRANSCRIPT_BYTES,
        CloudRouteKind::Exchange | CloudRouteKind::Setup => MAX_EXCHANGE_BODY,
        CloudRouteKind::UploadAttachment => MAX_ATTACHMENT_BYTES,
        // Two short evidence fields, even when JSON escapes each byte.
        CloudRouteKind::GateFailure => 16 * 1024,
        CloudRouteKind::BaselineFailure => 4 * 1024,
        _ => MAX_CLOUD_BODY,
    }
}

/// Counts each key's requests in fixed windows of [`RATE_WINDOW_MS`].
#[derive(Default)]
struct RateLimit {
    windows: Mutex<HashMap<String, (i64, u32)>>,
}

impl RateLimit {
    /// Whether `key` may send one more request at `now` under `rate` per window, counting it
    /// if so.
    fn allow(&self, key: &str, rate: u32, now: Timestamp) -> bool {
        let window = now.millis() / RATE_WINDOW_MS;
        let mut windows = self.windows.lock().unwrap_or_else(PoisonError::into_inner);
        // Keys of past windows are forgotten, so the map holds only the tokens in use now.
        if windows.len() > 1024 {
            windows.retain(|_, (at, _)| *at == window);
        }
        let entry = windows.entry(key.to_owned()).or_insert((window, 0));
        if entry.0 != window {
            *entry = (window, 0);
        }
        if entry.1 >= rate {
            return false;
        }
        entry.1 += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_over_its_rate_waits_for_the_next_window() {
        let limit = RateLimit::default();
        let start = Timestamp::parse("2026-12-01T00:00:00Z").unwrap();
        for _ in 0..3 {
            assert!(limit.allow("a", 3, start));
        }
        assert!(!limit.allow("a", 3, start.plus_seconds(59.0)));
        assert!(limit.allow("b", 3, start), "each key counts apart");
        assert!(limit.allow("a", 3, start.plus_seconds(60.0)));
    }

    #[test]
    fn transcript_upload_slots_are_capped_and_released_on_drop() {
        let state = CloudState::beside(std::path::Path::new("hub.db"), None);
        let mut held = Vec::new();
        for _ in 0..MAX_TRANSCRIPT_UPLOADS {
            held.push(
                state
                    .acquire_transcript_slot()
                    .expect("slot below cap should be granted"),
            );
        }
        assert!(
            state.acquire_transcript_slot().is_none(),
            "uploads beyond MAX_TRANSCRIPT_UPLOADS must be refused"
        );
        held.pop();
        assert!(
            state.acquire_transcript_slot().is_some(),
            "dropping a slot frees it for the next upload"
        );
    }
}
