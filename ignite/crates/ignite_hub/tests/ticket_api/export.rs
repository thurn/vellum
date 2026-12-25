//! `GET /export` limited to one epic, and compressed.

use serde_json::{Value, json};

use super::{Fixture, Hub};

/// The IDs on the pages of `/export?<filter>`, read to the end.
fn exported(hub: &Hub, filter: &str) -> Vec<String> {
    let mut ids: Vec<String> = vec![];
    loop {
        let after = ids.last().cloned().unwrap_or_default();
        let page = hub.get(&format!("/export?{filter}&after={after}"));
        assert_eq!(page.status, 200, "{}", page.text);
        if page.text.is_empty() {
            return ids;
        }
        ids.extend(page.text.lines().map(|line| {
            let row: Value = serde_json::from_str(line).unwrap();
            row["id"].as_str().unwrap().to_owned()
        }));
    }
}

#[test]
fn an_export_of_an_ancestor_holds_every_ticket_under_it_and_no_other() {
    let fixture = Fixture::new("ancestor-export");
    let hub = fixture.start();
    let mut ops = vec![
        json!({"op": "create", "fields": {"title": "Epic", "type": "epic"}}),
        json!({"op": "create", "fields": {"title": "Other"}}),
        json!({"op": "create", "parent": "$0", "fields": {"title": "Inner", "type": "epic"}}),
        json!({"op": "create", "parent": "$2", "fields": {"title": "Grandchild"}}),
    ];
    // More than the 200 tickets of one page.
    ops.extend((0..205).map(
        |n| json!({"op": "create", "parent": "$0", "fields": {"title": format!("Child {n}")}}),
    ));
    let receipt = hub.post("/batch", &json!({ "ops": ops }));
    let ids: Vec<String> = receipt["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|result| result["id"].as_str().unwrap().to_owned())
        .collect();
    let mut under = ids[2..].to_vec();
    under.sort_unstable();
    assert_eq!(exported(&hub, &format!("ancestor={}", ids[0])), under);

    let unknown = hub.get("/export?ancestor=TZZZZZZ");
    assert_eq!(unknown.status, 404, "{}", unknown.text);
}

#[test]
fn an_export_is_compressed_only_for_a_client_that_accepts_gzip() {
    let fixture = Fixture::new("gzip-export");
    let hub = fixture.start();
    let note = "the same history again ".repeat(100_000);
    hub.post(
        "/batch",
        &json!({"ops": [
            {"op": "create", "fields": {"title": "Long"}},
            {"op": "comment", "id": "$0", "text": note},
        ]}),
    );
    let get = |headers: &[String]| hub.send("GET", "/pj/api/export", None, headers);
    let plain = get(&[]);
    assert_eq!(plain.header("Content-Encoding"), None);
    assert!(plain.text.len() > note.len());
    let refused = get(&["Accept-Encoding: gzip;q=0".to_owned()]);
    assert_eq!(refused.header("Content-Encoding"), None);
    let small = get(&["Accept-Encoding: br, gzip".to_owned()]);
    assert_eq!(small.header("Content-Encoding"), Some("gzip"));
    assert!(small.text.len() * 10 < plain.text.len());
}
