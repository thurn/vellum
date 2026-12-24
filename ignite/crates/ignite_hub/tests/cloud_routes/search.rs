//! A cloud session finds tickets of any epic by their text, as `ignite ticket search` does on a
//! fleet machine.

use super::support::*;
use super::*;

#[test]
fn a_cloud_session_finds_another_epics_ticket_by_words_of_its_body() {
    let hubs = Hubs::start("search");
    let filed = hubs.batch(&json!([
        {"op": "create", "fields": {"title": "Set", "type": "epic", "status": "open"}},
        {"op": "create", "parent": "$0", "fields": {"title": "Sweep"}},
        {"op": "create", "fields": {"title": "Other", "type": "epic", "status": "open"}},
        {"op": "create", "parent": "$2", "fields": {
            "title": "Tokens are hidden", "labels": ["ui"],
            "body": "The battlefield row in `layout/row.rs` is too short."}},
    ]));
    let id = |i: usize| filed["results"][i]["id"].as_str().unwrap().to_owned();
    let tokens = hubs.session(&id(1));
    let read = |path: &str| hubs.cloud("GET", path, Some(&tokens.work), b"");

    let found = read("/search?search=row.rs+battlefield&status=open");
    assert_eq!(found.status, 200, "{}", found.text());
    assert_eq!(
        found.json(),
        json!([{"id": id(3), "title": "Tokens are hidden", "status": "open",
            "priority": 2, "labels": ["ui"]}])
    );
    assert_eq!(
        read("/search?search=row.rs&status=closed").json(),
        json!([])
    );
    for bad in [
        "/search",
        "/search?search=+",
        "/search?search=row&status=lost",
        "/search?search=row&limit=-1",
        "/search?search=row&label=ui",
    ] {
        assert_eq!(read(bad).status, 400, "{bad}");
    }
}

#[test]
fn a_cloud_search_answers_at_most_twenty_tickets() {
    let hubs = Hubs::start("search-limit");
    let creates: Vec<Value> = (0..25)
        .map(|n| json!({"op": "create", "fields": {"title": format!("Row {n}")}}))
        .collect();
    let filed = hubs.batch(&json!(creates));
    let tokens = hubs.session(filed["results"][0]["id"].as_str().unwrap());
    let count = |path: &str| {
        let reply = hubs.cloud("GET", path, Some(&tokens.work), b"");
        reply.json().as_array().unwrap().len()
    };
    assert_eq!(count("/search?search=row"), 20);
    assert_eq!(count("/search?search=row&limit=100"), 20);
    assert_eq!(count("/search?search=row&limit=3"), 3);
}
