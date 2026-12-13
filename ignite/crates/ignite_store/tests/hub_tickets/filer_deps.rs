//! The dependency a ticket gets by default on the unlanded work of the session that filed it.

use serde_json::json;

use super::common::{Hub, create, create_with, pair};
use ignite_store::hub::filer_deps::{self, Waiter};

/// Applies `ops` through the hub's filer-dependency step, as `actor` does, and returns the IDs
/// created and what the step added.
fn file_as(
    hub: &mut Hub,
    actor: &str,
    ops: serde_json::Value,
) -> (
    Vec<String>,
    Vec<filer_deps::AddedDependency>,
) {
    let mut request: ignite_core::protocol::tickets::BatchRequest =
        serde_json::from_value(json!({"ops": ops})).unwrap();
    let added =
        filer_deps::add_filer_dependencies(&hub.conn, &mut request, actor)
            .unwrap();
    let ops = serde_json::to_value(&request.ops).unwrap();
    (hub.ids_as(actor, ops), added)
}

#[test]
fn a_ticket_filed_beside_the_filers_unlanded_ticket_depends_on_it() {
    let mut hub = Hub::new();
    let epic = hub.ids(json!([create("Epic", None, json!({"type": "epic"}))]))[0].clone();
    let ids = hub.ids(json!([
        create("Held", Some(&epic), json!({})),
        create("Other", Some(&epic), json!({})),
        create("Elsewhere", None, json!({})),
    ]));
    hub.post_as("me", json!([{"op": "claim", "id": ids[0]}]), json!([]))
        .unwrap();

    // A sibling of the held ticket depends on it; a child (which the held ticket waits for), a
    // ticket in another line, one that already lists it, and another session's filing do not.
    let (created, added) = file_as(
        &mut hub,
        "me",
        json!([
            create("Sibling", Some(&epic), json!({})),
            create("Child", Some(&ids[0]), json!({})),
            create("Unrelated", None, json!({})),
            create_with(
                "Listed",
                Some(&epic),
                json!({}),
                json!({"deps": [{"on": ids[0]}]})
            ),
        ]),
    );
    assert_eq!(
        added
            .iter()
            .map(|a| (a.op, a.on.to_string(), a.waiter))
            .collect::<Vec<_>>(),
        [(0, ids[0].clone(), Waiter::New)]
    );
    assert_eq!(hub.blocked_by(&created[0]), [pair(&ids[0], 2)]);
    assert_eq!(hub.blocked_by(&created[1]), []);
    assert_eq!(hub.blocked_by(&created[2]), []);
    let (_, none) = file_as(
        &mut hub,
        "someone-else",
        json!([create("Mine", Some(&epic), json!({}))]),
    );
    assert!(none.is_empty());
}

#[test]
fn an_audit_waits_on_the_ticket_its_holder_files_beside_it() {
    let mut hub = Hub::new();
    let epic = hub.ids(json!([create("Epic", None, json!({"type": "epic"}))]))[0].clone();
    let ids = hub.ids(json!([
        create("Audit", Some(&epic), json!({"labels": ["audit"]})),
        create("Ordinary", Some(&epic), json!({})),
    ]));
    let (audit, ordinary) = (&ids[0], &ids[1]);
    hub.post_as("auditor", json!([{"op": "claim", "id": audit}]), json!([]))
        .unwrap();

    // The audit lands nothing and closes only after the fixes it files, so the fix must not
    // wait on it: the audit waits on the fix instead. A create that already lists the audit
    // gets no reverse edge, which would form a cycle.
    let (created, added) = file_as(
        &mut hub,
        "auditor",
        json!([
            create("Fix", Some(&epic), json!({})),
            create_with(
                "Listed",
                Some(&epic),
                json!({}),
                json!({"deps": [{"on": audit}]})
            ),
        ]),
    );
    let fix = &created[0];
    assert_eq!(
        added
            .iter()
            .map(|a| (a.op, a.on.to_string(), a.waiter))
            .collect::<Vec<_>>(),
        [(0, audit.clone(), Waiter::Held)]
    );
    assert_eq!(hub.blocked_by(fix), []);
    assert_eq!(edges_of(&hub, audit), [pair(fix, 2)]);

    // A verify-acceptance ticket lands nothing either; an ordinary held ticket keeps the default.
    let verify = hub.ids(json!([create(
        "Verify",
        Some(&epic),
        json!({"metadata": {"verifies_acceptance": epic}})
    )]))[0]
        .clone();
    hub.post_as("verifier", json!([{"op": "claim", "id": verify}]), json!([]))
        .unwrap();
    let (created, _) = file_as(
        &mut hub,
        "verifier",
        json!([create("Missing work", Some(&epic), json!({}))]),
    );
    assert_eq!(hub.blocked_by(&created[0]), []);
    assert_eq!(edges_of(&hub, &verify), [pair(&created[0], 2)]);
    hub.post_as("coder", json!([{"op": "claim", "id": ordinary}]), json!([]))
        .unwrap();
    let (created, _) = file_as(
        &mut hub,
        "coder",
        json!([create("Follow-up", Some(&epic), json!({}))]),
    );
    assert_eq!(hub.blocked_by(&created[0]), [pair(ordinary, 2)]);
}

/// What `id` waits for through its dependencies (rule 2), leaving out its own state (rule 1):
/// a held ticket is `in_progress`.
fn edges_of(hub: &Hub, id: &str) -> Vec<(String, u8)> {
    let mut blockers = hub.blocked_by(id);
    blockers.retain(|(_, rule)| *rule == 2);
    blockers
}
