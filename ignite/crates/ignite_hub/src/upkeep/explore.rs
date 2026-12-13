//! Exploration findings share P2 tickets while they wait for approval. Each report keeps
//! its own check, commit, replay command, and output so a worker can investigate each one.

use rusqlite::Connection;

use ignite_core::protocol::hub::ExplorationFind;
use ignite_core::protocol::tickets::{TicketFields, TicketType};
use ignite_core::time::Timestamp;
use ignite_store::Result;

use super::filing::{self, Author, Filed, Filing};
use super::regressions::OUTPUT_LINES;
use super::signature::Signature;
use super::tail;

pub fn find(
    conn: &mut Connection,
    author: Author,
    find: &ExplorationFind,
    now: Timestamp,
) -> Result<Filed> {
    let check = find.check.as_str();
    let family = find.check.family();
    let body = format!(
        "The exploration check {check} failed at commit {} on {}.\n\n\
         replay: {}\n\n\
         output (last {OUTPUT_LINES} lines):\n{}",
        find.commit,
        find.host,
        find.replay,
        tail(&find.output, OUTPUT_LINES)
    );
    let signature = Signature::of_output(family, "found", "", &find.output, &find.host);
    // Two runs of a check on one commit can fail in different ways.
    let evidence = format!("{}:{}@{}", signature.key(), find.replay, find.commit);
    let filing = Filing {
        signature,
        evidence,
        fields: TicketFields {
            metadata: Some(
                [(
                    "exploration".to_owned(),
                    serde_json::json!({"commit": find.commit}),
                )]
                .into(),
            ),
            title: Some(format!("Investigate {family} findings")),
            body: Some(body),
            acceptance: Some(
                "Review the finding in the description and each report in the comments. \
                 Record which findings reproduce, what was fixed, and any follow-up needed. \
                 When a product defect is confirmed, add its smallest regression case and put \
                 that case's full check name in ticket metadata under minimized_reproducer."
                    .to_owned(),
            ),
            ticket_type: Some(TicketType::Bug),
            priority: Some(2),
            labels: Some(vec![format!("found-by:{family}")]),
            ..TicketFields::default()
        },
        deps: Vec::new(),
        released: false,
        person: false,
    };
    let filed = filing::file(conn, author, &filing, now)?;
    if ignite_store::hub::audits::policy(conn)?.enabled() {
        ignite_store::hub::findings::discovered(conn, &filed.ticket, &find.check, now)?;
    }
    Ok(filed)
}

#[cfg(test)]
mod tests;

/// Only the normal worker pool may launch a nightly job. A disabled or full cloud pool
/// leaves the CPU unspent and visible as a shortfall in the nightly report.
pub(super) fn schedule(conn: &mut Connection, now: Timestamp, offset: i32) -> Result<Vec<String>> {
    use super::schedules::SCHEDULE;
    use ignite_core::protocol::tickets::{BatchRequest, Operation, Status};
    use ignite_store::hub::audits::nightly;
    use ignite_store::hub::batch::{self, BatchOutcome};

    let mut filed = Vec::new();
    for offer in nightly::offers(conn, now, offset)? {
        let family = &offer.family;
        let kind = if offer.matrix {
            "matrix"
        } else {
            "exploration"
        };
        let fields = TicketFields {
            title: Some(format!("Run the nightly {family} {kind} for {}",offer.night)),
            body: Some(format!(
                "Run `ignite audit --nightly <ticket>` with this ticket's own ID in the claimed cloud tree.  It checks out verified commit {} and accounts for up to {:.0} CPU seconds.  The command reports failures and the remaining allowance. Keep the tree clean, make no code changes and close the ticket with the actual result, including any shortfall.",
                offer.commit,offer.cpu_s)),
            acceptance: Some("Record executed CPU time and any shortfall. An expired or disabled allocation runs no work.".into()),
            metadata: Some([("nightly_audit".to_owned(),serde_json::json!({"commit":offer.commit,"family":family,"night":offer.night}))].into()),
            labels: Some(vec!["machine:cloud".into(),"tier:light".into(),"audit".into()]),
            ticket_type: Some(TicketType::Task),
            status: Some(Status::Open),
            priority: Some(4),
            ..TicketFields::default()
        };
        let request = BatchRequest {
            preconditions: Vec::new(),
            ops: vec![Operation::Create {
                fields,
                parent: None,
                deps: Vec::new(),
                request_key: Some(format!("nightly-{}-{family}", offer.night)),
            }],
        };
        if let BatchOutcome::Applied(reply) =
            batch::apply(conn, &request, SCHEDULE.actor, SCHEDULE.machine, now)?
        {
            let id = &reply.results[0].id;
            nightly::mark(conn, &offer, id)?;
            filed.push(id.to_string());
        }
    }
    Ok(filed)
}
