use super::common::{Hub, create};
use ignite_core::protocol::promotion::VerifiedPrefix;
use ignite_store::hub::{tickets, tips};
use serde_json::json;

#[test]
fn a_split_inherits_one_frozen_estimate_and_an_epic_has_independent_work() {
    let mut hub = Hub::new();
    let ids = hub.ids(json!([
        create("Project", None, json!({"type":"epic"})),
        create("One behavior", Some("$0"), json!({"estimate_minutes":60})),
        create("First part", Some("$1"), json!({"estimate_minutes":30})),
        create("Separate behavior", Some("$0"), json!({"estimate_minutes":90})),
        {"op":"claim","id":"$2"},
        {"op":"update","id":"$2","set":{"estimate_minutes":200}},
        create("Second part", Some("$1"), json!({"estimate_minutes":50})),
        {"op":"claim","id":"$6"},
        {"op":"claim","id":"$3"}
    ]));
    let one = tickets::load(&hub.conn, &ids[2]).unwrap().unwrap();
    let two = tickets::load(&hub.conn, &ids[6]).unwrap().unwrap();
    let separate = tickets::load(&hub.conn, &ids[3]).unwrap().unwrap();
    assert_eq!(one.acceptance_id.as_ref(), Some(&ids[1]));
    assert_eq!(one.acceptance_id, two.acceptance_id);
    assert_eq!(one.frozen_weight.unwrap() + two.frozen_weight.unwrap(), 60);
    assert_eq!(one.estimate_minutes, Some(200));
    assert_eq!(separate.acceptance_id.as_ref(), Some(&ids[3]));
    assert_eq!(separate.frozen_weight, Some(90));
    assert!(
        hub.post(json!([create(
            "Extra weight",
            Some(&ids[1]),
            json!({"frozen_weight":100})
        )]))
        .is_err()
    );
    assert!(
        hub.post(json!([{"op":"update","id":ids[2],"set":{"acceptance_id":"extra"}}]))
            .is_err()
    );
    assert!(
        hub.post(json!([{"op":"update","id":ids[2],"set":{"frozen_weight":500}}]))
            .is_err()
    );
}

#[test]
fn only_the_first_successful_verified_prefix_proves_promotion() {
    let mut hub = Hub::new();
    let original = json!({"commit":"aaaa","machine":"m-test","state":"verified"});
    let old: VerifiedPrefix = serde_json::from_value(original.clone()).unwrap();
    assert!(old.promoted.is_none());
    tips::verified_prefix(&mut hub.conn, &old, hub.now).unwrap();
    let count = |hub: &Hub| {
        hub.conn
            .query_row("SELECT count(*) FROM promoted_commits", [], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap()
    };
    assert_eq!(count(&hub), 0);
    let mut report = original;
    report["commit"] = json!("bbbb");
    report["state"] = json!("failed");
    report["promoted"] =
        json!([{"commit":"aaaa","product":true},{"commit":"bbbb","product":false}]);
    let failed = serde_json::from_value(report.clone()).unwrap();
    tips::verified_prefix(&mut hub.conn, &failed, hub.now).unwrap();
    assert_eq!(count(&hub), 0);
    report["state"] = json!("verified");
    let promoted = serde_json::from_value(report).unwrap();
    tips::verified_prefix(&mut hub.conn, &promoted, hub.now).unwrap();
    tips::verified_prefix(&mut hub.conn, &promoted, hub.now.plus_seconds(120.0)).unwrap();
    assert_eq!(count(&hub), 2);
    let first = hub
        .conn
        .query_row(
            "SELECT prefix_sha,promoted_at FROM promoted_commits WHERE commit_sha='aaaa'",
            [],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )
        .unwrap();
    assert_eq!(first, ("bbbb".to_owned(), hub.now.to_string()));
}

#[test]
fn a_reservation_freezes_the_estimate_before_a_worker_claims_it() {
    use ignite_core::protocol::hub::Reservation;
    use ignite_store::hub::fleet;
    let mut hub = Hub::new();
    let ids = hub.ids(json!([create(
        "A task",
        None,
        json!({"estimate_minutes":45})
    )]));
    let id = &ids[0];
    let fields = || tickets::load(&hub.conn, id).unwrap().unwrap();
    assert_eq!(fields().acceptance_id.as_ref(), Some(id));
    assert_eq!(fields().frozen_weight, None);
    fleet::reserve(
        &hub.conn,
        &Reservation {
            ticket: id.parse().unwrap(),
            machine: "m-test".parse().unwrap(),
            session: "worker".parse().unwrap(),
            expires_at: fleet::reservation_expiry(hub.now),
            code: "reserved".into(),
            provider: None,
            master_blocker: false,
        },
    )
    .unwrap();
    assert_eq!(fields().frozen_weight, Some(45));
}
