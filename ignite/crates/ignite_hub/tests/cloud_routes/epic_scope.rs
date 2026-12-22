//! A cloud session without the `coordinator` label can list open descendants of its own
//! outermost epic (or a ticket below it) and add plain `blocks` dependencies between tickets in
//! that epic, while refusing other epics, cycles, external/non-blocks edges, removals and
//! tickets with no epic.

use super::*;

struct Fixture {
    hubs: Hubs,
    epic: String,
    sub: String,
    worker: String,
    leftovers: String,
    vocab: String,
    closed: String,
    other: String,
    outside: String,
    orphan: String,
}

fn seed(name: &str) -> Fixture {
    let hubs = Hubs::start(name);
    let filed = hubs.batch(&json!([
        {"op": "create", "fields": {"title": "Set", "type": "epic", "status": "open"}},
        {"op": "create", "parent": "$0", "fields": {"title": "Playable", "type": "epic", "status": "open"}},
        {"op": "create", "parent": "$1", "fields": {"title": "Batch 1"}},
        {"op": "create", "parent": "$1", "fields": {"title": "Leftovers"}},
        {"op": "create", "parent": "$1", "fields": {"title": "Vocab"}},
        {"op": "create", "parent": "$1", "fields": {"title": "Done"}},
        {"op": "create", "fields": {"title": "Other", "type": "epic", "status": "open"}},
        {"op": "create", "parent": "$6", "fields": {"title": "Outside"}},
        {"op": "create", "fields": {"title": "Orphan"}},
        {"op": "close", "id": "$5", "reason": "Done"}
    ]));
    let id = |i: usize| filed["results"][i]["id"].as_str().unwrap().to_owned();
    Fixture {
        hubs,
        epic: id(0),
        sub: id(1),
        worker: id(2),
        leftovers: id(3),
        vocab: id(4),
        closed: id(5),
        other: id(6),
        outside: id(7),
        orphan: id(8),
    }
}

fn ticket(hubs: &Hubs, id: &str) -> Value {
    send(
        hubs.private(),
        "GET",
        &format!("/pj/api/tickets/{id}"),
        Some(&hubs.machine_token),
        b"",
    )
    .json()
}

#[test]
fn a_cloud_session_lists_open_tickets_within_its_own_epic() {
    let f = seed("epic-list");
    let tokens = f.hubs.session(&f.worker);
    let read = |path: &str| f.hubs.cloud("GET", path, Some(&tokens.work), b"");

    let listed = read(&format!("/descendants?ancestor={}", f.epic));
    assert_eq!(listed.status, 200, "{}", listed.text());
    let listed_json = listed.json();
    let listed_ids: Vec<&str> = listed_json
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_str().unwrap())
        .collect();
    assert!(listed_ids.contains(&f.worker.as_str()) && listed_ids.contains(&f.leftovers.as_str()));
    assert!(!listed_ids.contains(&f.closed.as_str()) && !listed_ids.contains(&f.outside.as_str()));

    let sub_listed = read(&format!("/descendants?ancestor={}", f.sub));
    assert_eq!(sub_listed.status, 200, "{}", sub_listed.text());
    assert!(sub_listed.text().contains(&f.vocab));

    for target in [&f.other, &f.outside] {
        let refused = read(&format!("/descendants?ancestor={target}"));
        assert_eq!(refused.status, 403, "{target}: {}", refused.text());
        assert!(
            refused.text().contains(&f.epic),
            "{target}: {}",
            refused.text()
        );
    }
    let no_ancestor = read("/descendants");
    assert_eq!(no_ancestor.status, 400, "{}", no_ancestor.text());
    assert!(
        no_ancestor.text().contains("--ancestor"),
        "{}",
        no_ancestor.text()
    );

    let orphan_tokens = f.hubs.session(&f.orphan);
    let refused_list = f.hubs.cloud(
        "GET",
        &format!("/descendants?ancestor={}", f.epic),
        Some(&orphan_tokens.work),
        b"",
    );
    assert_eq!(refused_list.status, 403, "{}", refused_list.text());
    assert!(
        refused_list.text().contains("no epic"),
        "{}",
        refused_list.text()
    );
}

#[test]
fn a_cloud_session_links_tickets_within_its_own_epic() {
    let f = seed("epic-dep");
    let tokens = f.hubs.session(&f.worker);
    let post = |body: Value| {
        f.hubs.cloud(
            "POST",
            "/tickets",
            Some(&tokens.work),
            body.to_string().as_bytes(),
        )
    };

    let linked = post(json!({"ops": [{"op": "dep_add", "id": f.leftovers, "on": f.vocab}]}));
    assert_eq!(linked.status, 200, "{}", linked.text());
    assert!(
        ticket(&f.hubs, &f.leftovers)["blocked_by"]
            .to_string()
            .contains(&f.vocab)
    );
    let filed_and_linked = post(json!({"ops": [
        {"op": "create", "parent": f.sub, "fields": {"title": "New vocab"}},
        {"op": "dep_add", "id": f.leftovers, "on": "$0"}
    ]}));
    assert_eq!(filed_and_linked.status, 200, "{}", filed_and_linked.text());
    let new_vocab = filed_and_linked.json()["results"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        ticket(&f.hubs, &f.leftovers)["blocked_by"]
            .to_string()
            .contains(&new_vocab)
    );

    let cycle = post(json!({"ops": [{"op": "dep_add", "id": f.vocab, "on": f.leftovers}]}));
    assert_eq!(cycle.status, 400, "{}", cycle.text());
    assert!(
        cycle.text().to_lowercase().contains("cycle"),
        "{}",
        cycle.text()
    );
    for (op, expected) in [
        (
            json!({"op": "dep_add", "id": f.leftovers, "on": f.outside}),
            f.epic.as_str(),
        ),
        (
            json!({"op": "dep_add", "id": f.outside, "on": f.leftovers}),
            f.epic.as_str(),
        ),
        (
            json!({"op": "dep_add", "id": f.leftovers, "on": f.vocab, "external": true}),
            "external",
        ),
        (
            json!({"op": "dep_add", "id": f.leftovers, "on": f.vocab, "kind": "related"}),
            "plain blocks",
        ),
        (
            json!({"op": "dep_remove", "id": f.leftovers, "on": f.vocab}),
            "every operation",
        ),
    ] {
        let refused = post(json!({"ops": [op.clone()]}));
        assert_eq!(refused.status, 400, "{op}: {}", refused.text());
        assert!(
            refused.text().contains(expected),
            "{op}: {}",
            refused.text()
        );
    }

    let orphan_tokens = f.hubs.session(&f.orphan);
    let refused_dep = f.hubs.cloud(
        "POST",
        "/tickets",
        Some(&orphan_tokens.work),
        json!({"ops": [{"op": "dep_add", "id": f.leftovers, "on": f.vocab}]})
            .to_string()
            .as_bytes(),
    );
    assert_eq!(refused_dep.status, 400, "{}", refused_dep.text());
    assert!(
        refused_dep.text().contains("no epic"),
        "{}",
        refused_dep.text()
    );
}

#[test]
fn only_a_coordinator_reads_open_descendants_and_its_parent_plan() {
    let hubs = Hubs::start("coordinator-reads");
    let filed = hubs.batch(&json!([
        {"op": "create", "fields": {"title": "Parent", "type": "epic", "status": "open"}},
        {"op": "create", "fields": {"title": "Other", "type": "epic", "status": "open"}},
        {"op": "create", "parent": "$0", "fields": {"title": "Planner", "labels": ["coordinator"]}},
        {"op": "create", "parent": "$0", "fields": {"title": "Finished"}},
        {"op": "create", "parent": "$1", "fields": {"title": "Unrelated"}},
        {"op": "close", "id": "$3", "reason": "Done"}
    ]));
    let id = |i: usize| filed["results"][i]["id"].as_str().unwrap();
    let tokens = hubs.session(id(2));
    let read = |path: &str| hubs.cloud("GET", path, Some(&tokens.work), b"");
    let list = format!("/descendants?ancestor={}", id(0));
    let plan = format!("/plan?epic={}", id(0));
    let descendants = read(&list);
    assert_eq!(descendants.status, 200, "{}", descendants.text());
    assert_eq!(descendants.json().as_array().unwrap().len(), 1);
    assert_eq!(descendants.json()[0]["id"], id(2));
    let checked = read(&plan);
    assert_eq!(checked.status, 200, "{}", checked.text());
    assert!(!checked.text().contains("Finished"));
    assert!(!checked.text().contains("Unrelated"));
    for key in ["settings", "machines", "providers"] {
        assert!(checked.json().get(key).is_none());
    }
    assert_eq!(read(&format!("/plan?epic={}", id(1))).status, 403);
    assert_eq!(
        read(&format!("/descendants?ancestor={}", id(4))).status,
        400
    );
    for path in [
        "/descendants",
        "/plan",
        &format!("{list}&all=1"),
        &format!("{plan}&epic={}", id(1)),
    ] {
        assert_eq!(read(path).status, 400, "{path}");
    }
    for path in ["/fleet", "/graph", "/tickets"] {
        assert_eq!(read(path).status, 404, "{path}");
    }
    hubs.batch(&json!([{"op": "update", "id": id(2), "remove_labels": ["coordinator"]}]));
    // Without the coordinator label, the session still lists its own epic, but cannot list
    // another epic or check a plan.
    assert_eq!(read(&list).status, 200);
    let other_epic = format!("/descendants?ancestor={}", id(1));
    let refused_other = read(&other_epic);
    assert_eq!(refused_other.status, 403, "{}", refused_other.text());
    assert!(
        refused_other.text().contains(id(0)),
        "{}",
        refused_other.text()
    );
    let refused_plan = read(&plan);
    assert_eq!(refused_plan.status, 403, "{}", refused_plan.text());
    assert!(
        refused_plan.text().contains("coordinator"),
        "{}",
        refused_plan.text()
    );
    for path in [&list, &plan] {
        assert_eq!(
            hubs.cloud("GET", path, Some(&tokens.report), b"").status,
            401
        );
    }
}
