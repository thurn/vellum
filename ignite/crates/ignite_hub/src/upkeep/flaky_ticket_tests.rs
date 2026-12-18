//! Flakes reported from a ticket's own tree go to that ticket, not to the family's triage.

use ignite_core::ids::TicketId;
use ignite_core::protocol::hub::FlakyReport;
use ignite_core::protocol::tickets::{Operation, TicketFields, TicketType};
use ignite_core::traits::Clock;
use ignite_store::hub::{self, checks};

use super::Upkeep;
use super::guard_tests::flaky;
use super::tests::{all_tickets, apply, check_state, comment_count, list_check, start};

/// A test that exists only in a worker's unlanded tree flaked under that worker's `ignite test`.
/// Its family is in the always set, which today files an "always-set checks flake" ticket for
/// the family; an ordinary check from the same tree would be switched off and batched. Both
/// must go to the worker's ticket instead, and a flake from tip verification keeps today's path.
#[test]
fn a_flake_from_a_tickets_tree_goes_to_that_ticket_and_not_the_family() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let mut upkeep = Upkeep::new(None).unwrap();
    for name in ["platform:new_test", "ui:changed"] {
        list_check(&mut conn, name);
    }
    let worker = apply(
        &mut conn,
        vec![Operation::Create {
            fields: TicketFields {
                title: Some("Host a game for a guest".to_owned()),
                ticket_type: Some(TicketType::Task),
                ..TicketFields::default()
            },
            parent: None,
            deps: Vec::new(),
            request_key: None,
        }],
        clock.now(),
    )
    .remove(0);
    let own = |report: FlakyReport| FlakyReport {
        ticket: Some(TicketId::new(worker.clone()).unwrap()),
        ..report
    };
    let always = own(FlakyReport {
        always: true,
        ..flaky("platform:new_test", "aaaa", "m-1:one")
    });
    checks::record_flaky(&conn, &always, clock.now()).unwrap();
    checks::record_flaky(
        &conn,
        &own(flaky("ui:changed", "aaaa", "m-1:one")),
        clock.now(),
    )
    .unwrap();

    let report = upkeep.pass(&mut conn, clock.now()).unwrap();
    assert!(
        report.tickets_filed.is_empty(),
        "{:?}",
        report.tickets_filed
    );
    assert!(report.checks_switched_off.is_empty());
    assert_eq!(check_state(&conn, "ui:changed"), "on");
    assert_eq!(all_tickets(&conn, clock.now()).len(), 1);
    assert_eq!(comment_count(&conn, &worker), 1);
    let comments = ignite_store::hub::tickets::comments(&conn, &worker).unwrap();
    let text = &comments.last().unwrap().text;
    assert!(text.contains("platform:new_test"), "{text}");
    assert!(text.contains("ui:changed failed in m-1:one"), "{text}");
    assert_eq!(checks::filed_flakes(&conn, &worker).unwrap().len(), 2);

    // Later passes leave them with the ticket.
    clock.advance(60.0);
    let report = upkeep.pass(&mut conn, clock.now()).unwrap();
    assert!(report.tickets_filed.is_empty());

    // The same check flaking at the tip, with no ticket, still files for the family.
    clock.advance(60.0);
    let tip = FlakyReport {
        always: true,
        ..flaky("platform:new_test", "bbbb", "m-1:two")
    };
    checks::record_flaky(&conn, &tip, clock.now()).unwrap();
    let report = upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(report.tickets_filed.len(), 1);
    assert_ne!(report.tickets_filed[0], worker);
}
