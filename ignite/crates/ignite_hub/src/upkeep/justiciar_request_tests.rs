//! A session's request for a justiciar while other justiciar tickets are open.

use ignite_core::ids::TicketId;
use ignite_core::protocol::hub::{
    ExistingJusticiar, JusticiarAnswer, JusticiarReport, JusticiarRequest,
};
use ignite_core::protocol::tickets::{Operation, Status, TicketFields};
use ignite_core::traits::Clock;
use ignite_store::hub;
use rusqlite::Connection;

use super::filing::UPKEEP;
use super::justiciar;
use super::tests::{all_tickets, apply, comment_count, start};

/// A request that only cygnus can work, as `ignite justiciar --here` sends it.
fn request(session: &str, reason: &str, existing: ExistingJusticiar) -> JusticiarRequest {
    JusticiarRequest {
        report: JusticiarReport {
            subject: format!("request:{session}"),
            title: format!("Justiciar asked for: {reason}"),
            details: format!("Asked by {session}:\n\n{reason}"),
            evidence: format!("{session} {reason}"),
            machine: "m-1".parse().unwrap(),
            host: "cygnus".to_owned(),
            on_machine: true,
            person: false,
        },
        existing: Some(existing),
    }
}

fn send(conn: &mut Connection, request: &JusticiarRequest) -> JusticiarAnswer {
    justiciar::request(conn, UPKEEP, request, start().now()).unwrap()
}

fn listed(answer: &JusticiarAnswer) -> Vec<&TicketId> {
    assert_eq!(answer.ticket, None);
    answer.open.iter().map(|open| &open.ticket).collect()
}

const FIRST: &str =
    "Disk full on cygnus: / had 913 MB free and 'just count-gate --relative' failed";
const SECOND: &str = "The disk of cygnus is full, so runs fail with 'No space left on device'";

#[test]
fn a_second_session_reporting_one_full_disk_joins_the_first_ticket() {
    let mut conn = hub::open_in_memory().unwrap();
    let first = send(&mut conn, &request("cli-1", FIRST, ExistingJusticiar::Ask));
    let ticket = first.ticket.unwrap();
    assert!(!first.joined);

    let asked = send(&mut conn, &request("cli-2", SECOND, ExistingJusticiar::Ask));
    assert_eq!(listed(&asked), [&ticket]);
    assert!(asked.open[0].title.contains(FIRST));
    assert_eq!(all_tickets(&conn, start().now()).len(), 1);
    assert_eq!(comment_count(&conn, ticket.as_str()), 0);

    let same = ExistingJusticiar::Same {
        ticket: ticket.clone(),
    };
    let joined = send(&mut conn, &request("cli-2", SECOND, same));
    assert_eq!(joined.ticket.as_ref(), Some(&ticket));
    assert!(joined.joined);
    assert_eq!(all_tickets(&conn, start().now()).len(), 1);
    assert_eq!(comment_count(&conn, ticket.as_str()), 1);
}

#[test]
fn a_new_request_files_its_own_ticket_even_for_a_session_that_has_one_open() {
    let mut conn = hub::open_in_memory().unwrap();
    let first = send(&mut conn, &request("cli-1", FIRST, ExistingJusticiar::Ask));
    let other = request("cli-1", "git is missing", ExistingJusticiar::New);
    let second = send(&mut conn, &other);
    assert_ne!(first.ticket, second.ticket);
    assert!(!second.joined);
    assert_eq!(send(&mut conn, &other).ticket, second.ticket);
    assert_eq!(all_tickets(&conn, start().now()).len(), 2);
}

#[test]
fn a_request_for_one_machine_is_not_asked_about_another_machines_ticket() {
    let mut conn = hub::open_in_memory().unwrap();
    let first = send(&mut conn, &request("cli-1", FIRST, ExistingJusticiar::Ask));
    let mut jarvis = request("cli-2", "The disk is full", ExistingJusticiar::Ask);
    jarvis.report.machine = "m-2".parse().unwrap();
    jarvis.report.host = "jarvis".to_owned();
    let second = send(&mut conn, &jarvis);
    assert!(second.ticket.is_some() && second.ticket != first.ticket);

    // A request any machine can work is asked about both.
    let mut anywhere = request("cli-3", "Every push fails", ExistingJusticiar::Ask);
    anywhere.report.on_machine = false;
    assert_eq!(listed(&send(&mut conn, &anywhere)).len(), 2);
}

#[test]
fn a_closed_ticket_cannot_be_joined() {
    let mut conn = hub::open_in_memory().unwrap();
    let first = send(&mut conn, &request("cli-1", FIRST, ExistingJusticiar::Ask));
    let ticket = first.ticket.unwrap();
    apply(
        &mut conn,
        vec![Operation::Update {
            id: ticket.to_string(),
            set: Some(TicketFields {
                status: Some(Status::Closed),
                ..TicketFields::default()
            }),
            add_labels: Vec::new(),
            remove_labels: Vec::new(),
            set_meta: std::collections::BTreeMap::new(),
            unset_meta: Vec::new(),
        }],
        start().now(),
    );
    let same = ExistingJusticiar::Same { ticket };
    let answer = send(&mut conn, &request("cli-2", SECOND, same));
    assert!(listed(&answer).is_empty());
    assert_eq!(all_tickets(&conn, start().now()).len(), 1);
}
