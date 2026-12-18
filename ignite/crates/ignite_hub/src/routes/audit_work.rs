//! Fleet workers can ask for persistent work. Nightly work requires the ticket's
//! cloud token or a fleet machine that holds the ticket.

use ignite_core::explore::AuditRequest;
use ignite_core::ids::TicketId;
use ignite_core::protocol::Outcome;
use ignite_core::time::Timestamp;
use ignite_store::hub::{audits, tickets};
use rusqlite::{Connection, params};

use super::{
    Response,
    checks::{failure, store_failure},
};
use crate::auth::Writer;
use crate::upkeep::{explore, filing::Author};

pub(super) fn handle(
    conn: &mut Connection,
    writer: &Writer,
    cloud: Option<&TicketId>,
    bytes: &[u8],
    now: Timestamp,
) -> Response {
    let Ok(request) = serde_json::from_slice::<AuditRequest>(bytes) else {
        return failure(400, "invalid audit request");
    };
    let machine = writer.machine.as_str();
    match (&request, cloud) {
        (AuditRequest::Nightly { ticket }, Some(held)) if ticket == held => {}
        (AuditRequest::Nightly { ticket }, None) => match tickets::load(conn, ticket.as_str()) {
            Ok(Some(held))
                if held.status == ignite_core::protocol::tickets::Status::InProgress
                    && held.machine.as_ref() == Some(&writer.machine) => {}
            Err(error) => return store_failure(&error),
            _ => return failure(403, "this machine does not hold the nightly ticket"),
        },
        // The status report only reads the fleet's audit history. A cloud session working an
        // audit's repair ticket checks with it whether the night's audit ran in full, and was
        // refused until 2026-12-14.
        (AuditRequest::Poll { .. }, None)
        | (AuditRequest::Status | AuditRequest::Credits | AuditRequest::Health, _) => {}
        (AuditRequest::Finish(done), _) => {
            // A fleet daemon reports both persistent and nightly runs assigned to it.
            // A cloud token is additionally restricted to the ticket it names.
            let held = cloud.map(TicketId::as_str);
            let matched = conn.query_row(
                "SELECT family,commit_sha,finished_at IS NULL FROM audit_runs
                 WHERE id=?1 AND machine=?2 AND (?3 IS NULL OR ticket=?3)",
                params![done.id, machine, held],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, bool>(2)?,
                    ))
                },
            );
            let Ok((family, commit, pending)) = matched else {
                return failure(403, "unknown audit assignment");
            };
            if done.report.is_some() && !done.finds.is_empty() {
                return failure(400, "scheduled matrices cannot claim exploration findings");
            }
            if done.outcome == Some(Outcome::Fail) && done.report.is_none() && done.finds.is_empty()
            {
                return failure(
                    400,
                    "failed exploration batch must report at least one finding",
                );
            }
            if pending {
                for find in &done.finds {
                    if find.machine != writer.machine
                        || find.check.family() != family
                        || find.commit.as_str() != commit
                    {
                        return failure(400, "exploration result does not match the assignment");
                    }
                }
                for find in &done.finds {
                    let author = Author {
                        actor: &writer.actor,
                        machine,
                    };
                    if let Err(error) = explore::report(conn, author, find, now) {
                        return store_failure(&error);
                    }
                }
            }
        }
        _ => return failure(403, "this worker has no matching nightly ticket"),
    }
    match audits::work(conn, machine, &request, now) {
        Ok(reply) => Response::json(200, &serde_json::json!(reply)),
        Err(error) => store_failure(&error),
    }
}

#[cfg(test)]
#[path = "audit_work_tests.rs"]
mod tests;
