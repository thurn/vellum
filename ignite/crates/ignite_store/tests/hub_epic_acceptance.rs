//! Closing an epic's last descendant: an epic with an acceptance gets a child that verifies it
//! instead of closing, and closes when that child does; an epic without one closes at once.
// The shared helpers in `common` take JSON by value, as every test file that uses them does.
#![allow(clippy::needless_pass_by_value)]

mod common;

use serde_json::json;

use common::{Hub, create, create_with};
use ignite_core::ids::TicketId;
use ignite_core::protocol::tickets::{OperationResult, Status, TicketType};
use ignite_store::hub::pins;

fn close(hub: &mut Hub, id: &str) -> OperationResult {
    hub.batch(json!([{"op": "close", "id": id, "reason": "Done"}]))
        .results
        .remove(0)
}

fn names(ids: &[TicketId]) -> Vec<String> {
    ids.iter().map(ToString::to_string).collect()
}

#[test]
fn the_last_child_of_an_epic_with_an_acceptance_files_a_verify_child() {
    let mut hub = Hub::new();
    let ids = hub.ids(json!([
        create(
            "Fast",
            None,
            json!({"type": "epic", "priority": 1, "acceptance": "Lands in 2 minutes."})
        ),
        create("Part", Some("$0"), json!({"labels": ["tier:sonnet"]})),
        create("Design", Some("$0"), json!({"labels": ["tier:opus", "x"]})),
    ]));
    let [epic, part, design] = [&ids[0], &ids[1], &ids[2]];
    close(&mut hub, part);
    let last = close(&mut hub, design);

    assert!(last.closed.is_empty());
    let verify = format!("{epic}.3");
    assert_eq!(names(&last.filed), [verify.as_str()]);
    assert_eq!(hub.show(epic).ticket.status, Status::Open);
    let shown = hub.show(&verify).ticket;
    assert_eq!(shown.title, format!("Verify {epic}'s acceptance"));
    assert_eq!(shown.status, Status::Open);
    assert_eq!(shown.ticket_type, TicketType::Task);
    assert_eq!(shown.priority, 1);
    assert_eq!(shown.labels, ["tier:opus", "needs:fleet"]);
    assert!(
        shown.body.ends_with("Lands in 2 minutes."),
        "{}",
        shown.body
    );
    assert_eq!(
        hub.list(json!({"ready": true, "ancestor": epic})),
        [verify.as_str()]
    );

    // The verify session files missing work under the epic, then closes its own ticket.
    let missing = hub
        .ids(json!([create("Missing", Some(epic.as_str()), json!({}))]))
        .remove(0);
    let verified = close(&mut hub, &verify);
    assert!(verified.closed.is_empty() && verified.filed.is_empty());
    // The missing work closing asks for the acceptance to be measured again.
    let refiled = close(&mut hub, &missing);
    let second = format!("{epic}.5");
    assert_eq!(names(&refiled.filed), [second.as_str()]);
    assert_eq!(hub.show(epic).ticket.status, Status::Open);

    // A verify ticket closing with nothing else live closes the epic.
    let done = close(&mut hub, &second);
    assert_eq!(names(&done.closed), [epic.as_str()]);
    assert!(done.filed.is_empty());
    assert_eq!(hub.show(epic).ticket.status, Status::Closed);
}

#[test]
fn a_fleet_acceptance_verifier_bypasses_only_its_inherited_cloud_pin() {
    let mut hub = Hub::new();
    let ids = hub.ids(json!([
        create(
            "Epic",
            None,
            json!({
                "type": "epic",
                "acceptance": "Measure the result.",
                "labels": ["machine:cloud", "provider:codex", "no-provider:other"]
            })
        ),
        create("Part", Some("$0"), json!({"labels": ["needs:fleet"]})),
    ]));
    let part = &ids[1];
    let filed = close(&mut hub, part);
    let verify = filed.filed[0].as_str();

    assert_eq!(
        pins::of(&hub.conn, part).unwrap().machine.as_deref(),
        Some("cloud")
    );
    let verifier_pins = pins::of(&hub.conn, verify).unwrap();
    assert_eq!(verifier_pins.machine, None);
    assert_eq!(verifier_pins.provider.as_deref(), Some("codex"));
    assert!(verifier_pins.excludes_provider("other"));

    for machine in ["jarvis", "cloud"] {
        hub.batch(json!([{
            "op": "update", "id": verify,
            "set": {"labels": ["needs:fleet", format!("machine:{machine}")]}
        }]));
        assert_eq!(
            pins::of(&hub.conn, verify).unwrap().machine.as_deref(),
            Some(machine)
        );
    }
}

#[test]
fn an_epic_without_an_acceptance_closes_with_its_last_child() {
    let mut hub = Hub::new();
    let ids = hub.ids(json!([
        create(
            "Outer",
            None,
            json!({"type": "epic", "acceptance": "Measured."})
        ),
        create(
            "Inner",
            Some("$0"),
            json!({"type": "epic", "acceptance": "  "})
        ),
        create("Task", Some("$1"), json!({})),
    ]));
    let [outer, inner, task] = [&ids[0], &ids[1], &ids[2]];
    let closed = close(&mut hub, task);
    // The inner epic closes; the outer one, which has an acceptance, is verified instead.
    assert_eq!(names(&closed.closed), [inner.as_str()]);
    assert_eq!(names(&closed.filed), [format!("{outer}.2")]);
    assert_eq!(hub.show(outer).ticket.status, Status::Open);
}

#[test]
fn reopening_a_child_makes_an_open_verify_child_wait_on_it() {
    let mut hub = Hub::new();
    let ids = hub.ids(json!([
        create(
            "Epic",
            None,
            json!({"type": "epic", "acceptance": "Measured."})
        ),
        create("Child", Some("$0"), json!({})),
    ]));
    let [epic, child] = [&ids[0], &ids[1]];

    let closed = close(&mut hub, child);
    let verify = format!("{epic}.2");
    assert_eq!(names(&closed.filed), [verify.as_str()]);
    assert_eq!(
        hub.list(json!({"ready": true, "ancestor": epic})),
        [verify.as_str()]
    );

    hub.batch(json!([{"op": "reopen", "id": child}]));
    assert_eq!(
        hub.list(json!({"ready": true, "ancestor": epic})),
        [child.as_str()]
    );
    assert!(
        hub.blocked_by(&verify)
            .iter()
            .any(|(blocker, _)| blocker == child),
        "expected {verify} to be blocked by {child}, got {:?}",
        hub.blocked_by(&verify)
    );

    // Closing the reopened child unblocks the existing verify child without filing another.
    let reclosed = close(&mut hub, child);
    assert!(reclosed.filed.is_empty());
    assert_eq!(
        hub.list(json!({"ready": true, "ancestor": epic})),
        [verify.as_str()]
    );
}

#[test]
fn filing_a_new_child_makes_an_open_verify_child_wait_on_it() {
    let mut hub = Hub::new();
    let ids = hub.ids(json!([
        create(
            "Epic",
            None,
            json!({"type": "epic", "acceptance": "Measured."})
        ),
        create("Child", Some("$0"), json!({})),
    ]));
    let [epic, child] = [&ids[0], &ids[1]];

    close(&mut hub, child);
    let verify = format!("{epic}.2");
    assert_eq!(
        hub.list(json!({"ready": true, "ancestor": epic})),
        [verify.as_str()]
    );

    let added = hub
        .ids(json!([create("Follow-up", Some(epic.as_str()), json!({}))]))
        .remove(0);
    assert_eq!(
        hub.list(json!({"ready": true, "ancestor": epic})),
        [added.as_str()]
    );
    assert!(
        hub.blocked_by(&verify)
            .iter()
            .any(|(blocker, _)| blocker == &added),
        "expected {verify} to be blocked by {added}, got {:?}",
        hub.blocked_by(&verify)
    );
}

#[test]
fn justiciar_and_incident_tickets_need_the_fleet_unless_they_name_a_capability() {
    let mut hub = Hub::new();
    let ids = hub.ids(json!([
        create("Stall", None, json!({"labels": ["justiciar"]})),
        create("Outage", None, json!({"labels": ["incident"]})),
        create(
            "Recordings",
            None,
            json!({"labels": ["incident", "needs:arena"]})
        ),
        create("Ordinary", None, json!({"labels": ["x"]})),
    ]));
    let labels = |id: &String| hub.show(id).ticket.labels;
    assert_eq!(labels(&ids[0]), ["justiciar", "needs:fleet"]);
    assert_eq!(labels(&ids[1]), ["incident", "needs:fleet"]);
    assert_eq!(labels(&ids[2]), ["incident", "needs:arena"]);
    assert_eq!(labels(&ids[3]), ["x"]);
}

#[test]
fn older_ticket_updates_leave_the_acceptance_id_and_frozen_estimate_intact() {
    use ignite_core::protocol::tickets::Ticket;

    let mut hub = Hub::new();
    let ids = hub.ids(json!([
        create("Epic", None, json!({"type": "epic"})),
        create(
            "First",
            Some("$0"),
            json!({"acceptance_id": "change-a", "frozen_weight": 15})
        ),
        create("Second", Some("$0"), json!({})),
    ]));
    let legacy = hub.show(&ids[0]).ticket;
    let mut wire = json!(legacy);
    assert!(wire.get("acceptance_id").is_none());
    assert!(wire.get("frozen_weight").is_none());
    wire["future_field"] = json!("ignored");
    assert_eq!(serde_json::from_value::<Ticket>(wire).unwrap(), legacy);

    hub.batch(json!([
        {"op": "update", "id": ids[2], "set": {"acceptance_id": "change-a", "frozen_weight": 0}},
        {"op": "update", "id": ids[1], "set": {"estimate_minutes": 25}},
        {"op": "update", "id": ids[2], "set": {"title": "Revised"}},
    ]));
    for (id, weight) in [(&ids[1], 15), (&ids[2], 0)] {
        let ticket = hub.show(id).ticket;
        assert_eq!(ticket.acceptance_id.as_deref(), Some("change-a"));
        assert_eq!(ticket.frozen_weight, Some(weight));
        assert_eq!(
            serde_json::from_value::<Ticket>(json!(ticket)).unwrap(),
            ticket
        );
    }
}

#[test]
fn a_dependent_stays_blocked_until_the_last_child_of_its_prerequisite_closes() {
    let mut hub = Hub::new();
    let ids = hub.ids(json!([
        create("Prerequisite", None, json!({})),
        create("Original child", Some("$0"), json!({})),
        create_with(
            "Dependent",
            None,
            json!({}),
            json!({"deps": [{"on": "$0"}]})
        ),
    ]));
    let [parent, original, dependent] = [&ids[0], &ids[1], &ids[2]];
    let child = hub
        .ids(json!([create("New child", Some(parent), json!({}))]))
        .remove(0);
    hub.batch(json!([{"op": "close", "id": original, "reason": "Complete"}]));
    assert!(
        hub.show(parent)
            .children
            .iter()
            .any(|c| c.as_str() == child)
    );
    assert!(!hub.show(dependent).ready);
    hub.batch(json!([{"op": "close", "id": child, "reason": "Complete"}]));
    assert_eq!(hub.show(parent).ticket.status, Status::Closed);
    assert!(hub.show(dependent).ready);
}
