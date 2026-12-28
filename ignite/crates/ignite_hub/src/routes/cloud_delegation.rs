//! Delegated commands' routes (see [`ignite_core::protocol::delegation`]): on the cloud
//! listener a session asks for a command and reads its result with its work token, and on the
//! private listener a fleet machine takes a command and sends its result with its machine token.
//!
//! The cloud listener routes hold no database connection while waiting for a result, so a
//! session's long-poll holds only a request thread. `POST /delegations/next` on the private
//! listener uses the route's connection to look up the asking machine's registered hostname.

use std::collections::BTreeMap;
use std::time::Duration;

use rusqlite::Connection;
use serde_json::json;

use ignite_core::config::Delegate;
use ignite_core::protocol::delegation::{
    DELEGATIONS_ROUTE, DelegationAsk, DelegationQueued, DelegationRequest, MAX_PROGRESS_BYTES,
    MAX_RESULT_BYTES, MAX_WAIT_S, NEXT_ROUTE, PROGRESS_SUFFIX, decode,
};
use ignite_core::time::Timestamp;
use ignite_store::hub::cloud_tokens::Grant;
use ignite_store::hub::fleet;

use super::{failure, unknown};
use crate::delegations::{Daemon, Delegations, NotTaken, Read, Refused};
use crate::routes::{Request, Response, checks::store_failure};

/// The largest request body of a delegated command: its name and arguments.
pub const MAX_REQUEST_BODY: u64 = 16 * 1024;

/// Whether `path`, after `/cloud/v1`, is a delegated command's route.
pub fn is_delegation(path: &str) -> bool {
    path == DELEGATIONS_ROUTE || path.starts_with("/delegations/")
}

/// The session that made a request, and the daemons that have reported to the hub lately.
pub struct Asker<'a> {
    pub grant: &'a Grant,
    pub daemons: &'a [Daemon],
    /// The delegates the hub's `ignite.toml` declares.
    pub delegates: Option<&'a BTreeMap<String, Delegate>>,
}

/// `POST /cloud/v1/delegations` and `GET /cloud/v1/delegations/<id>?wait=<seconds>`.
pub fn cloud(
    delegations: &Delegations,
    asker: &Asker,
    method: &str,
    path: &str,
    query: &[(String, String)],
    body: &[u8],
    now: Timestamp,
) -> Response {
    match method {
        "POST" if path == DELEGATIONS_ROUTE => {
            let Ok(request) = serde_json::from_slice::<DelegationRequest>(body) else {
                return failure(400, "the body must be a delegation request");
            };
            let grant = asker.grant;
            match delegations.submit(
                &grant.ticket,
                &grant.session,
                &request,
                asker.daemons,
                asker.delegates,
                now,
            ) {
                Ok(id) => Response::json(200, &json!(DelegationQueued { id })),
                Err(Refused::Invalid(message)) => failure(400, &message),
                Err(Refused::Busy(message)) => failure(429, &message),
                Err(Refused::Unserved(message)) => failure(409, &message),
            }
        }
        "GET" => {
            let id = &path["/delegations/".len()..];
            let wait = query
                .iter()
                .find(|(key, _)| key == "wait")
                .and_then(|(_, value)| value.parse::<u32>().ok())
                .unwrap_or(0)
                .min(MAX_WAIT_S);
            let wait = Duration::from_secs(u64::from(wait));
            match delegations.read(id, &asker.grant.session, wait, now) {
                Read::Unknown => failure(404, "no delegated command of this session has this id"),
                Read::Pending(pending) => Response::json(202, &json!(pending)),
                Read::Done(body) => Response {
                    status: 200,
                    content_type: "application/octet-stream",
                    body,
                    headers: Vec::new(),
                },
            }
            .with_header("Cache-Control", "no-store".to_owned())
        }
        _ => unknown(),
    }
}

/// `POST /delegations/next`, `PUT /delegations/<id>` and a fleet run's
/// `PUT /delegations/<id>/progress` on the private listener, which need a machine's token.
/// `None` for any other path.
pub fn private(
    conn: &Connection,
    delegations: &Delegations,
    delegates: Option<&BTreeMap<String, Delegate>>,
    request: &Request,
    now: Timestamp,
) -> Option<Response> {
    if !is_delegation(&request.path) || request.path == DELEGATIONS_ROUTE {
        return None;
    }
    let Some(writer) = &request.writer else {
        return Some(failure(401, "Missing or unknown token"));
    };
    let machine = writer.machine.as_str();
    Some(match (request.method.as_str(), request.path.as_str()) {
        ("POST", NEXT_ROUTE) => match serde_json::from_slice::<DelegationAsk>(&request.body) {
            Ok(ask) => {
                // Delegate pins name machines as `ignite.toml` does, by hostname rather than ID.
                let hostname = match fleet::name_of(conn, machine) {
                    Ok(name) => name,
                    Err(error) => return Some(store_failure(&error)),
                };
                let job = delegations.ask(&ask.names, delegates, machine, hostname.as_deref(), now);
                Response::json(200, &json!(job))
            }
            Err(error) => failure(400, &format!("invalid ask: {error}")),
        },
        ("PUT", path) if path.ends_with(PROGRESS_SUFFIX) => {
            let id = &path["/delegations/".len()..path.len() - PROGRESS_SUFFIX.len()];
            if request.body.len() > 4 * MAX_PROGRESS_BYTES {
                return Some(failure(413, "the progress line is too long"));
            }
            let line = String::from_utf8_lossy(&request.body);
            match delegations.progress(id, machine, &line, now) {
                Ok(()) => Response::json(200, &json!({ "stored": true })),
                Err(_) => failure(404, "this machine runs no fleet run with this id"),
            }
        }
        ("PUT", path) => {
            let id = &path["/delegations/".len()..];
            if request.body.len() as u64 > MAX_RESULT_BYTES {
                return Some(failure(413, "the result is too large"));
            }
            if let Err(error) = decode(&request.body) {
                return Some(failure(400, &error));
            }
            match delegations.finish(id, machine, request.body.clone(), now) {
                Ok(()) => Response::json(200, &json!({ "stored": true })),
                Err(NotTaken::Unknown) => failure(404, "this machine runs no command with this id"),
                Err(NotTaken::Full) => failure(507, "the hub holds too many results now"),
            }
        }
        _ => failure(405, "use POST /delegations/next or PUT /delegations/<id>"),
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use ignite_core::config::{Delegate, Os};
    use ignite_core::ids::{CloudSessionId, TicketId};
    use ignite_core::protocol::delegation::{
        DelegationAsk, DelegationJob, DelegationRequest, DelegationResult, NEXT_ROUTE, encode,
    };
    use ignite_core::protocol::hub::MachineRegister;
    use ignite_core::time::Timestamp;
    use ignite_store::hub::{fleet, open_in_memory};

    use super::private;
    use crate::auth::Writer;
    use crate::delegations::{Delegations, Read, Refused};
    use crate::routes::Request;

    fn at(seconds: f64) -> Timestamp {
        Timestamp::parse("2026-01-01T00:00:00Z")
            .unwrap()
            .plus_seconds(seconds)
    }

    fn machine_reg(id: &str, name: &str) -> MachineRegister {
        MachineRegister {
            machine: id.parse().unwrap(),
            name: name.to_owned(),
            os: Os::Macos,
            cores: 8,
            memory_mb: 32_768,
            families: Vec::new(),
            version: "abc".to_owned(),
        }
    }

    fn pinned_delegates(machine: &str) -> BTreeMap<String, Delegate> {
        let mut delegates = BTreeMap::new();
        delegates.insert(
            "efficiency".to_owned(),
            Delegate {
                capability: "fleet".to_owned(),
                machine: Some(machine.to_owned()),
                program: vec!["true".to_owned()],
                root_variable: None,
                root_default: ".efficiency".to_owned(),
                verbs: BTreeMap::from([("sql".to_owned(), Vec::new())]),
                first_words: BTreeMap::new(),
                extensions: Vec::new(),
            },
        );
        delegates
    }

    fn post_next(machine_id: &str, names: &[&str]) -> Request {
        Request {
            method: "POST".to_owned(),
            path: NEXT_ROUTE.to_owned(),
            query: Vec::new(),
            body: serde_json::to_vec(&DelegationAsk {
                names: names.iter().map(|s| (*s).to_owned()).collect(),
            })
            .unwrap(),
            writer: Some(Writer {
                machine: machine_id.parse().unwrap(),
                actor: machine_id.to_owned(),
            }),
            headers: Vec::new(),
        }
    }

    /// A machine authenticates with its machine ID (`m-...`), while a delegate's `machine` pin
    /// names its registered hostname. `POST /delegations/next` matches the pin against the
    /// registered hostname, and `PUT /delegations/<id>` still recognizes the machine by its ID.
    #[test]
    fn pinned_delegate_matches_registered_hostname_not_machine_id() {
        let conn = open_in_memory().unwrap();
        fleet::register(&conn, &machine_reg("m-1", "jarvis"), at(0.0)).unwrap();
        fleet::register(&conn, &machine_reg("m-2", "other"), at(0.0)).unwrap();

        let delegates = pinned_delegates("jarvis");
        let delegations = Delegations::default();
        let ticket: TicketId = "T1234".parse().unwrap();
        let session: CloudSessionId = "cse_aaaaaaaaaaaaaaaaaaaa".parse().unwrap();
        let req = DelegationRequest {
            name: "efficiency".to_owned(),
            args: vec!["sql".to_owned(), "SELECT 1".to_owned()],
            run: None,
        };

        // Another machine asking for the pinned delegate does not count as serving it.
        let resp = private(
            &conn,
            &delegations,
            Some(&delegates),
            &post_next("m-2", &["efficiency"]),
            at(0.0),
        )
        .unwrap();
        assert_eq!(resp.status, 200);
        let later = at(60.0);
        assert!(matches!(
            delegations.submit(&ticket, &session, &req, &[], None, later),
            Err(Refused::Unserved(_))
        ));

        // The pinned machine's ask uses its machine ID, whose registered hostname is `jarvis`.
        let resp = private(
            &conn,
            &delegations,
            Some(&delegates),
            &post_next("m-1", &["efficiency"]),
            later,
        )
        .unwrap();
        assert_eq!(resp.status, 200);
        let id = delegations
            .submit(&ticket, &session, &req, &[], None, later)
            .expect("pinned machine serves the delegate via its registered hostname");

        // The other machine still cannot take the queued job.
        let resp = private(
            &conn,
            &delegations,
            Some(&delegates),
            &post_next("m-2", &["efficiency"]),
            later,
        )
        .unwrap();
        let taken: Option<DelegationJob> = serde_json::from_slice(&resp.body).unwrap();
        assert!(taken.is_none());

        // The pinned machine takes the job and finishes it with the same machine ID.
        let resp = private(
            &conn,
            &delegations,
            Some(&delegates),
            &post_next("m-1", &["efficiency"]),
            later,
        )
        .unwrap();
        let taken: Option<DelegationJob> = serde_json::from_slice(&resp.body).unwrap();
        assert_eq!(taken.map(|job| job.id), Some(id.clone()));

        let body = encode(
            &DelegationResult {
                exit: Some(0),
                stdout: "1\n".to_owned(),
                machine: "jarvis".to_owned(),
                ..DelegationResult::default()
            },
            &[],
        );
        let finish = Request {
            method: "PUT".to_owned(),
            path: format!("/delegations/{id}"),
            query: Vec::new(),
            body: body.clone(),
            writer: Some(Writer {
                machine: "m-1".parse().unwrap(),
                actor: "m-1".to_owned(),
            }),
            headers: Vec::new(),
        };
        let resp = private(&conn, &delegations, Some(&delegates), &finish, later).unwrap();
        assert_eq!(resp.status, 200);
        assert!(matches!(
            delegations.read(&id, &session, std::time::Duration::ZERO, later),
            Read::Done(got) if got == body
        ));
    }
}
