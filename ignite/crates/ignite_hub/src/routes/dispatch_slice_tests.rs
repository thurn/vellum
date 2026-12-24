//! A reservation carries a whole proposed slice or just its original task.

use super::super::adaptive;
use super::super::tests::{
    at, claim, claim_reserved, file, free, landed, open, post, register, release,
};
use ignite_core::fleet::MachineState;
use ignite_core::ids::TicketId;
use ignite_store::hub::{fleet, fleet_settings, slices, tickets};
use rusqlite::Connection;
use serde_json::{Value, json};

const SESSION: &str = "cli-claude-91bb235c";
fn planned(n: usize) -> (Connection, Vec<TicketId>, Value) {
    let mut db = open();
    register(&mut db);
    let tasks = (0..n).map(|i| format!("Task {i}")).collect::<Vec<_>>();
    let specs: Vec<_> = tasks
        .iter()
        .map(|t| (t.as_str(), &["slice:adapter", "lane:adapter"][..], &[][..]))
        .collect();
    let ids = file(&mut db, &specs);
    for (i, id) in ids.iter().enumerate() {
        db.execute(
            "UPDATE tickets SET body=?2,cores=1 WHERE id=?1",
            [
                id.as_str(),
                &format!("Edit `engine/cards/set/task_{i}.rs`."),
            ],
        )
        .unwrap();
    }
    adaptive::publish(&db, true).unwrap();
    let (status, reserved) = post(&mut db, "/next", &free("m-1", &["local_a"]), at(1.));
    assert_eq!(status, 200, "{reserved}");
    assert_eq!(reserved["ticket"], ids[0].as_str(), "{reserved}");
    let mut request = claim_reserved(&reserved, SESSION);
    request["accept_bundle"] = json!(true);
    (db, ids, request)
}
fn take(db: &mut Connection, request: &Value, n: usize) {
    let (code, value) = post(db, "/claims", request, at(2.));
    assert_eq!(code, 200, "{value}");
    assert_eq!(
        value["companions"].as_array().map_or(0, Vec::len),
        n - 1,
        "{value}"
    );
}

#[test]
fn a_bundle_keeps_one_reservation_and_each_commit_owner_through_rollback_and_retries() {
    let (mut db, ids, request) = planned(5);
    take(&mut db, &request, 4);
    for field in ["tree", "accept_bundle"] {
        let mut stale = request.clone();
        stale[field] = if field == "tree" {
            json!("tree-02")
        } else {
            json!(false)
        };
        assert_eq!(post(&mut db, "/claims", &stale, at(2.)).0, 409);
    }
    let id = ids[0].as_str();
    let members = slices::members(&db, id).unwrap();
    assert_eq!(members.len(), 4);
    assert_eq!(
        post(&mut db, "/claims", &claim(ids[1].as_str(), "other"), at(3.)).0,
        409
    );
    assert!(
        tickets::load(&db, ids[4].as_str())
            .unwrap()
            .unwrap()
            .assignee
            .is_none()
    );
    adaptive::publish(&db, false).unwrap();
    take(&mut db, &request, 4);
    let mut done = landed(id, SESSION, "One gate");
    let files: Vec<_> = members.iter().flat_map(|m| m.files.clone()).collect();
    done["work"]["files"] = json!(files);
    done["work"]["bundle"] = json!(members);
    assert_eq!(post(&mut db, "/landed", &done, at(4.)).0, 409);
    assert_eq!(slices::members(&db, id).unwrap().len(), 4);
    done["work"]["commits"] = json!(["abc1234", "abc1235", "abc1236", "abc1237"]);
    for _ in 0..2 {
        let (status, response) = post(&mut db, "/landed", &done, at(5.));
        assert!(slices::members(&db, id).unwrap().is_empty());
        assert_eq!(status, 200, "{response}");
    }
    for (i, m) in members.iter().enumerate() {
        let task = tickets::load(&db, m.ticket.as_str()).unwrap().unwrap();
        assert_eq!(task.status, super::Status::Closed);
        let work = task.landed.unwrap();
        assert_eq!(work.files, m.files);
        assert_eq!(work.commits.len(), 1);
        assert_eq!(
            work.commits[0].as_str(),
            done["work"]["commits"][i].as_str().unwrap()
        );
    }
}

#[test]
fn legacy_claimants_disabled_policy_checks_only_and_unavailable_siblings_are_single() {
    for scenario in 0..4 {
        let (mut db, ids, mut request) = planned(3);
        match scenario {
            0 => {
                request.as_object_mut().unwrap().remove("accept_bundle");
            }
            1 => adaptive::publish(&db, false).unwrap(),
            2 => {
                let name = fleet::name_of(&db, "m-1").unwrap().unwrap();
                let mut settings = fleet_settings::settings(&db).unwrap();
                let version = settings.version;
                settings.machines.entry(name).or_default().state = MachineState::ChecksOnly;
                fleet_settings::put(&mut db, version, settings, "operator", at(1.5)).unwrap();
            }
            _ => assert_eq!(
                post(&mut db, "/claims", &claim(ids[1].as_str(), "other"), at(1.)).0,
                200
            ),
        }
        take(&mut db, &request, 1);
        assert!(slices::members(&db, ids[0].as_str()).unwrap().is_empty());
    }
}
#[test]
fn a_clean_release_yields_every_companion() {
    let (mut db, ids, request) = planned(2);
    take(&mut db, &request, 2);
    for path in ["/release", "/close"] {
        let (code, reply) = post(&mut db, path, &release(ids[1].as_str(), SESSION), at(3.));
        assert_eq!(code, 409, "{reply}");
        assert!(reply.to_string().contains("bundle led by"), "{reply}");
    }
    assert_eq!(
        post(
            &mut db,
            "/release",
            &release(ids[0].as_str(), SESSION),
            at(4.)
        )
        .0,
        200
    );
    assert_eq!(
        post(&mut db, "/claims", &claim(ids[1].as_str(), "other"), at(5.)).0,
        200
    );
}

#[test]
fn a_warm_build_needs_a_fresh_report_with_a_shorter_queue_than_the_build() {
    use super::super::{
        placement_tests::{capacity, record},
        warm_products,
    };
    let (db, ids, _) = planned(2);
    let ticket = tickets::load(&db, ids[0].as_str()).unwrap().unwrap();
    db.execute("INSERT OR REPLACE INTO meta(key,value) VALUES('dispatch_check_families',?1)",[json!({"fast":{"paths":["engine/cards/**"],"products":["client"],"platforms":["linux"]}}).to_string()]).unwrap();
    let mut sample = capacity(true);
    record(&db, "m-1", &sample, at(1.));
    assert_eq!(warm_products(&db, &ticket, at(2.)).unwrap(), ["client"]);
    assert!(warm_products(&db, &ticket, at(125.)).unwrap().is_empty());
    // A request to verify a staging failure names a check and no files.
    let mut request = ticket.clone();
    request.body = String::new();
    request.acceptance = String::new();
    assert!(warm_products(&db, &request, at(2.)).unwrap().is_empty());
    let (commit, hash) = ("a".repeat(40), "b".repeat(64));
    request.metadata.insert(
        "baseline_verification".to_owned(),
        json!({"baseline": commit, "landing": "T1", "platform": null, "checks": [
            {"key": {"check": "fast:one", "platform": null, "hash": hash}, "candidate_hash": hash}
        ]}),
    );
    assert_eq!(warm_products(&db, &request, at(2.)).unwrap(), ["client"]);
    sample.queue_seconds = 100_000.;
    record(&db, "m-1", &sample, at(2.));
    assert!(warm_products(&db, &ticket, at(3.)).unwrap().is_empty());
    adaptive::publish(&db, false).unwrap();
    assert!(warm_products(&db, &ticket, at(1.)).unwrap().is_empty());
}

#[test]
fn a_successor_checks_every_commit_of_its_parent_bundle_and_uses_the_last_one() {
    let (mut db, ids, request) = planned(5);
    take(&mut db, &request, 4);
    let id = ids[0].as_str();
    let mut done = landed(id, SESSION, "One gate");
    let mut stack = request;
    stack["parent"] = json!(id);
    stack["pressure"] = done["pressure"].clone();
    stack["commit"] = json!("a".repeat(40));
    for action in ["begin", "ready"] {
        stack["action"] = json!(action);
        let (code, reply) = post(&mut db, "/stacks", &stack, at(3.));
        assert_eq!(code, 200, "{reply}");
        assert_eq!(reply["child"], ids[4].as_str());
    }
    let members = slices::members(&db, id).unwrap();
    done["work"]["files"] = json!(
        members
            .iter()
            .flat_map(|m| m.files.clone())
            .collect::<Vec<_>>()
    );
    done["work"]["bundle"] = json!(members);
    done["work"]["commits"] = json!(["abc1234", "abc1235", "abc1236", "abc1237"]);
    let (code, reply) = post(&mut db, "/landed", &done, at(4.));
    assert_eq!(code, 200, "{reply}");
    stack["action"] = json!("inspect");
    let (_, reply) = post(&mut db, "/stacks", &stack, at(5.));
    assert_eq!(reply["published"], "abc1237", "{reply}");
    db.execute(
        "UPDATE tickets SET status='open' WHERE id=?1",
        [ids[1].as_str()],
    )
    .unwrap();
    assert_eq!(post(&mut db, "/stacks", &stack, at(6.)).0, 409);
    db.execute("UPDATE tickets SET status='closed',landed=json_set(landed,'$.commits[0]','abc1238') WHERE id=?1",[ids[1].as_str()]).unwrap();
    let (_, reply) = post(&mut db, "/stacks", &stack, at(7.));
    assert_eq!(reply["published"], "abc1238", "{reply}");
}

#[test]
fn tasks_that_plan_the_same_file_are_never_bundled() {
    let (mut db, ids, request) = planned(3);
    db.execute(
        "UPDATE tickets SET body='Edit `engine/cards/set/task_0.rs`.' WHERE id=?1",
        [ids[1].as_str()],
    )
    .unwrap();
    take(&mut db, &request, 1);
    assert!(slices::members(&db, ids[0].as_str()).unwrap().is_empty());
}
