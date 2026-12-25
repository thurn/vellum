//! `POST /batch` given a batch whose keys `ignite ticket batch` derived from its file.

use serde_json::json;

use super::Fixture;

#[test]
fn a_batch_with_derived_keys_is_answered_from_the_first_filing_after_a_restart() {
    let fixture = Fixture::new("replay");
    let mut hub = fixture.start();
    let batch = json!({"ops": [
        {"op": "create", "fields": {"title": "Parent"}, "request_key": "batch:one:0"},
        {"op": "comment", "id": "$0", "text": "Once"},
    ]});
    let first = hub.post("/batch", &batch);
    assert!(first.get("existing").is_none());
    hub.stop();

    let hub = fixture.start();
    let again = hub.post("/batch", &batch);
    let id = first["results"][0]["id"].as_str().unwrap();
    assert_eq!(again["existing"], json!([id]));
    assert_eq!(again["results"], first["results"]);
    let ticket = hub.get(&format!("/tickets/{id}?comments=1")).json();
    assert_eq!(ticket["comments"].as_array().unwrap().len(), 1);
}
