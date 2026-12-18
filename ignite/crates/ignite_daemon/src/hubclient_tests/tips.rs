//! The tip routes a round asks before it builds a family.

use ignite_core::ids::{Commit, InputHash, MachineId};
use ignite_core::protocol::hub::{ResultKey, TipUnclaimed, TipUnclaimedBatch};
use ignite_core::traits::Hub;

use super::FakeHttpHub;

fn ask() -> TipUnclaimed {
    TipUnclaimed {
        commit: Commit::new("abcd").unwrap(),
        family: "unit@windows".to_owned(),
        machine: MachineId::new("m-1").unwrap(),
        batches: vec![TipUnclaimedBatch {
            batch: 3,
            checks: vec![ResultKey {
                check: "unit:a".parse().unwrap(),
                hash: InputHash::new("a".repeat(64)).unwrap(),
                platform: None,
            }],
        }],
    }
}

#[test]
fn unclaimed_checks_are_asked_of_their_route() {
    let hub = FakeHttpHub::start(|_, _, _| (200, r#"{"checks": ["unit:a"]}"#.to_owned()));
    let reply = hub.client().tip_unclaimed(&ask()).unwrap();
    assert_eq!(reply.checks, vec!["unit:a".parse().unwrap()]);
    let seen = hub.seen();
    assert_eq!(seen.len(), 1);
    assert_eq!(
        seen[0].method.clone() + " " + &seen[0].url,
        "POST /test/api/tips/unclaimed"
    );
    let sent: TipUnclaimed = serde_json::from_str(&seen[0].body).unwrap();
    assert_eq!(sent, ask());
}

/// With thousands of checks unrun, the reply passes the HTTP client's default 10 MiB cap. A
/// round that could not decode it built every family without knowing what other machines held.
#[test]
fn unclaimed_checks_are_decoded_from_a_reply_over_the_default_limit() {
    use ignite_core::protocol::hub::TipUnclaimedReply;

    let default_limit = 10 * 1024 * 1024;
    let checks: Vec<_> = (0..400_000)
        .map(|n| {
            format!("unit:check_with_a_long_name_{n:08}")
                .parse()
                .unwrap()
        })
        .collect();
    let body = serde_json::to_string(&TipUnclaimedReply { checks }).unwrap();
    assert!(body.len() > default_limit);

    let hub = FakeHttpHub::start(move |_, _, _| (200, body.clone()));
    let reply = hub.client().tip_unclaimed(&ask()).unwrap();
    assert_eq!(reply.checks.len(), 400_000);
}

/// A hub from before the route answers 404, which the round reads as an error and builds the
/// family as before.
#[test]
fn a_hub_without_the_route_is_an_error() {
    let hub = FakeHttpHub::start(|_, _, _| (404, r#"{"error": "no route"}"#.to_owned()));
    assert!(hub.client().tip_unclaimed(&ask()).is_err());
}

#[test]
fn an_older_hub_does_not_receive_a_fallback_through_the_ordinary_route() {
    use ignite_core::tipround::{TipCandidate, TipCandidateUpdate};

    let hub = FakeHttpHub::start(|_, _, _| (404, r#"{"error": "no route"}"#.to_owned()));
    let failed = Commit::new("dddd").unwrap();
    let update = TipCandidateUpdate {
        superseding: false,
        expected: Some(TipCandidate::staging(failed.clone())),
        replacement: TipCandidate::ancestor(Commit::new("bbbb").unwrap(), failed),
    };

    assert!(!hub.client().update_tip_candidate(&update).unwrap());
    let seen = hub.seen();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].url, "/test/api/tips/candidate/fallback");
}

#[test]
fn verifiers_cut_identical_batches_from_frozen_cost_pages() {
    use std::sync::Mutex;

    use ignite_core::protocol::hub::CHECK_PAGE_BYTES;
    use ignite_core::time::Timestamp;
    use ignite_core::tipround::{self, TipCostsPageRequest, TipCostsRequest};
    use ignite_hub::auth::Writer;
    use ignite_hub::routes::{Request, tip_rounds};
    use ignite_store::hub::{self, checks};

    let conn = hub::open_in_memory().unwrap();
    let names: Vec<_> = ["unit:a", "unit:b", "unit:c", "unit:d", "unit:e"]
        .map(|name| name.parse().unwrap())
        .into();
    for (name, cost) in ["unit:a", "unit:b", "unit:c", "unit:d", "unit:e"]
        .into_iter()
        .zip([45.0, 20.0, 30.0, 40.0, 10.0])
    {
        checks::add_cost(&conn, name, cost, "cpu_s", 0).unwrap();
    }
    let conn = Mutex::new(conn);
    let hub = FakeHttpHub::start(move |method, path, body| {
        assert_eq!(path, "/test/api/tips/costs");
        let mut asked: TipCostsPageRequest = serde_json::from_str(body).unwrap();
        assert_eq!(asked.limit, Some(tipround::TIP_COSTS_PAGE_SIZE));
        asked.limit = Some(2);
        let request = Request {
            method: method.to_owned(),
            path: "/tips/costs".to_owned(),
            query: Vec::new(),
            writer: Some(Writer {
                machine: MachineId::new("m-1").unwrap(),
                actor: "tester".to_owned(),
            }),
            body: serde_json::to_vec(&asked).unwrap(),
            headers: Vec::new(),
        };
        let mut conn = conn.lock().unwrap();
        let response = tip_rounds::handle(&mut conn, &request, Timestamp::EPOCH).unwrap();
        assert!(response.body.len() <= CHECK_PAGE_BYTES);
        if asked.after.is_none() {
            // New live costs recorded after the first page must never affect later pages.
            conn.execute("UPDATE check_costs SET costs = '[100.0]'", [])
                .unwrap();
        }
        (response.status, String::from_utf8(response.body).unwrap())
    });
    let request = TipCostsRequest {
        commit: Commit::new("abcd").unwrap(),
        family: "unit".to_owned(),
        claim_seconds: 60.0,
    };
    let first = hub.client().tip_costs(&request).unwrap();
    let second = hub
        .client()
        .tip_costs(&TipCostsRequest {
            claim_seconds: 15.0,
            ..request
        })
        .unwrap();
    assert_eq!(hub.seen().len(), 6);
    assert_eq!(first.costs.len(), names.len());
    assert_eq!(first.costs.get("unit:e"), Some(&10.0));
    assert_eq!(first, second);
    let batches = tipround::cut(&names, &first);
    assert_eq!(
        batches,
        [
            names[..2].to_vec(),
            names[2..4].to_vec(),
            names[4..].to_vec()
        ]
    );
    assert_eq!(tipround::cut(&names, &second), batches);
}

#[path = "tips/selection.rs"]
mod selection;

#[test]
fn recovery_can_read_a_large_legacy_incident_without_losing_the_last_input() {
    use ignite_core::tipround::shared::{Command, Obstacle, Reply};
    let mut obstacles: Vec<_> = (0..70_000)
        .map(|n| Obstacle {
            check: format!("unit:check_with_a_long_name_{n:08}")
                .parse()
                .unwrap(),
            cause: "missing listing or peer result".into(),
            inputs: vec![],
            broken_build: false,
            infrastructure: false,
            repair: None,
        })
        .collect();
    let last = obstacles.last_mut().unwrap();
    last.inputs.push("src".into());
    last.broken_build = true;

    let recovery = serde_json::json!({
        "oldest":"bbbb", "master":"aaaa", "candidate":"bbbb",
        "accepted_at":ignite_core::time::Timestamp::EPOCH,
        "last_evidence_at":ignite_core::time::Timestamp::EPOCH,
        "deadline":ignite_core::time::Timestamp::EPOCH,
        "obstacles":[], "resource":"waiting", "next_action":"retry", "empty_rounds":1
    });
    let body = serde_json::json!({"recovery":recovery})
        .to_string()
        .replace(
            "\"obstacles\":[]",
            &format!(
                "\"obstacles\":{}",
                serde_json::to_string(&obstacles).unwrap()
            ),
        );
    assert!(body.len() > 10 * 1024 * 1024);
    let hub = FakeHttpHub::start(move |_, _, _| (200, body.clone()));
    let reply: Reply = hub.client().candidate_round(&Command::Recovery).unwrap();
    let view = reply.recovery.unwrap();
    assert_eq!(view.missing_results, 0);
    let last = view.obstacles.last().unwrap();
    assert!(last.broken_build);
    assert_eq!(last.inputs, ["src"]);
    assert_eq!(hub.seen()[0].url, "/test/api/tips/shared");
}

#[test]
fn a_missing_recovery_body_is_an_error() {
    use ignite_core::tipround::shared::Command;
    let hub = FakeHttpHub::start(|_, _, _| (200, String::new()));
    assert!(hub.client().candidate_round(&Command::Recovery).is_err());
}
