//! What a cloud session reads of the ticket graph. It used to list only its own epic, so a
//! worker could not see whether another epic already held the ticket it was about to file.

use super::*;

#[test]
fn a_session_lists_any_tickets_with_the_fleets_filters_and_reads_the_graph() {
    let hubs = Hubs::start("lists");
    let filed = hubs.batch(&json!([
        {"op": "create", "fields": {"title": "Set", "type": "epic", "status": "open"}},
        {"op": "create", "parent": "$0", "fields": {"title": "Worker"}},
        {"op": "create", "parent": "$0", "fields": {"title": "Done"}},
        {"op": "create", "fields": {"title": "Other", "type": "epic", "status": "open"}},
        {"op": "create", "parent": "$3", "fields": {"title": "Outside", "labels": ["found"]}},
        {"op": "close", "id": "$2", "reason": "Done"}
    ]));
    let id = |i: usize| filed["results"][i]["id"].as_str().unwrap().to_owned();
    let tokens = hubs.session(&id(1));
    let private =
        |path: &str| send(hubs.private(), "GET", &format!("/pj/api{path}"), None, b"").json();
    for query in [
        String::new(),
        format!("?ancestor={}", id(3)),
        "?label=found".to_owned(),
        "?all=1&limit=2".to_owned(),
    ] {
        let path = format!("/tickets{query}");
        let listed = hubs.cloud("GET", &path, Some(&tokens.work), b"");
        assert_eq!(listed.status, 200, "{path}: {}", listed.text());
        assert_eq!(listed.json(), private(&path), "{path}");
        let refused = hubs.cloud("GET", &path, Some(&tokens.report), b"");
        assert_eq!(refused.status, 401, "{path}");
    }
    // A session started before `/tickets` was served asks for the older name.
    let older = hubs.cloud(
        "GET",
        &format!("/descendants?ancestor={}", id(3)),
        Some(&tokens.work),
        b"",
    );
    assert!(older.text().contains("Outside"), "{}", older.text());
    let graph = hubs.cloud("GET", "/graph", Some(&tokens.work), b"");
    assert_eq!(graph.status, 200, "{}", graph.text());
    assert_eq!(graph.json(), private("/graph"));
}

#[test]
fn a_session_checks_any_epics_plan_without_the_fleets_settings() {
    let hubs = Hubs::start("plans");
    let filed = hubs.batch(&json!([
        {"op": "create", "fields": {"title": "Parent", "type": "epic", "status": "open"}},
        {"op": "create", "parent": "$0", "fields": {"title": "Child"}}
    ]));
    let id = |i: usize| filed["results"][i]["id"].as_str().unwrap().to_owned();
    let worker = hubs.create("Worker", None);
    let tokens = hubs.session(&worker);
    let read = |path: &str| hubs.cloud("GET", path, Some(&tokens.work), b"");
    let plan = read(&format!("/plan?epic={}", id(0)));
    assert_eq!(plan.status, 200, "{}", plan.text());
    assert!(plan.text().contains(&id(1)), "{}", plan.text());
    for key in ["settings", "machines", "providers"] {
        assert!(plan.json().get(key).is_none(), "{key}");
    }
    for path in ["/plan".to_owned(), format!("/plan?epic={}", id(1))] {
        assert_eq!(read(&path).status, 400, "{path}");
    }
    assert_eq!(read("/fleet").status, 404);
}
