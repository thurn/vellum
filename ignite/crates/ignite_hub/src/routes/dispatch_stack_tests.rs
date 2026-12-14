use super::super::{
    adaptive,
    tests::{at, claim, file, landed, open, post, register},
};
use super::{Connection, Status, TicketId, Value, json};
use ignite_store::hub::tickets;

fn prepare(db: &mut Connection) -> (Vec<TicketId>, Value) {
    let ids = file(
        db,
        &[("first", &["lane:x"], &[]), ("second", &["lane:x"], &[])],
    );
    let id = ids[0].as_str();
    let mut request = claim(id, "local_a");
    assert_eq!(post(db, "/claims", &request, at(1.)).0, 200);
    request["parent"] = json!(id);
    request["commit"] = json!("1".repeat(40));
    request["action"] = json!("begin");
    request["pressure"] = landed(id, "local_a", "one")["pressure"].clone();
    (ids, request)
}
fn charge(db: &Connection, id: &TicketId) {
    db.execute("INSERT INTO records(machine,ticket,session,tree,verb,class,queued_s,wall_s,cpu_s,peak_mb,ignite,at)
        VALUES('m-1',?1,'local_a','tree-01','test','agent',0,2,4,1,'hash',?2)",[id.as_str(),&at(5.).to_string()]).unwrap();
}

#[test]
fn a_single_owner_keeps_its_successor_when_the_switch_is_turned_off() {
    let mut db = open();
    register(&mut db);
    let (ids, mut req) = prepare(&mut db);
    assert_eq!(post(&mut db, "/stacks", &req, at(2.)).0, 409);
    adaptive::publish(&db, true).unwrap();
    for _ in 0..2 {
        let (status, reply) = post(&mut db, "/stacks", &req, at(3.));
        assert_eq!(status, 200, "{reply}");
        assert_eq!(reply["child"], ids[1].as_str());
    }
    for key in ["session", "tree", "commit"] {
        let mut stale = req.clone();
        stale[key] = json!(if key == "commit" {
            "2".repeat(40)
        } else {
            "other".into()
        });
        assert_ne!(post(&mut db, "/stacks", &stale, at(4.)).0, 200);
    }
    assert_eq!(
        post(
            &mut db,
            "/claims",
            &claim(ids[1].as_str(), "another"),
            at(4.)
        )
        .0,
        409
    );
    req["action"] = json!("ready");
    assert_eq!(post(&mut db, "/stacks", &req, at(3.)).0, 200);
    adaptive::publish(&db, false).unwrap();
    charge(&db, &ids[1]);
    let done = landed(ids[0].as_str(), "local_a", "landed");
    for _ in 0..2 {
        let (status, reply) = post(&mut db, "/landed", &done, at(12.));
        assert_eq!(status, 200, "{reply}");
        assert!(reply["next"].is_null());
    }
    let child = tickets::load(&db, ids[1].as_str()).unwrap().unwrap();
    assert_eq!(child.status, Status::InProgress);
    assert_eq!(child.assignee.as_deref(), Some("local_a"));
    req["action"] = json!("inspect");
    let (_, reply) = post(&mut db, "/stacks", &req, at(13.));
    assert_eq!(reply["published"], "3a9e4c1");
    assert!((reply["wait_saved_s"].as_f64().unwrap() - 9.).abs() < 0.001);
    db.execute(
        "UPDATE tickets SET status='open',metadata=json_object('reverted',1) WHERE id=?1",
        [ids[0].as_str()],
    )
    .unwrap();
    assert_eq!(post(&mut db, "/stacks", &req, at(14.)).0, 409);
    assert_eq!(super::totals(&db, at(14.)).unwrap(), (4., 0.));
    charge(&db, &ids[1]);
    assert_eq!(super::totals(&db, at(14.)).unwrap(), (8., 0.));
}

#[test]
fn a_failed_gate_counts_only_the_childs_cpu_and_stops_more_speculation() {
    let mut db = open();
    register(&mut db);
    adaptive::publish(&db, true).unwrap();
    let (ids, mut req) = prepare(&mut db);
    let (code, reply) = post(&mut db, "/stacks", &req, at(2.));
    assert_eq!(code, 200, "{reply}");
    req["action"] = json!("ready");
    assert_eq!(post(&mut db, "/stacks", &req, at(2.)).0, 200);
    charge(&db, &ids[1]);
    db.execute("INSERT INTO records(machine,ticket,session,tree,verb,class,queued_s,wall_s,cpu_s,peak_mb,ignite,at)
        VALUES('m-1',?1,'local_a','landing-1','land','land',0,2,10,1,'hash',?2)",[ids[0].as_str(),&at(4.).to_string()]).unwrap();
    req["action"] = json!("pause");
    for _ in 0..2 {
        let (code, reply) = post(&mut db, "/stacks", &req, at(6.));
        assert_eq!(code, 200, "{reply}");
        assert_eq!(reply["discarded_cpu_s"], 4.);
        assert_eq!(reply["wait_saved_s"], 0.);
    }
    let release = super::super::tests::release(ids[0].as_str(), "local_a");
    assert_eq!(post(&mut db, "/release", &release, at(7.)).0, 200);
    let (_, new) = prepare(&mut db);
    let (code, reply) = post(&mut db, "/stacks", &new, at(10.));
    assert_eq!(code, 409);
    assert!(reply.to_string().contains("discarded CPU"), "{reply}");
    // The loss ages out, so one failure does not stop speculation for good.
    let (code, reply) = post(&mut db, "/stacks", &new, at(10. + 86_400.));
    assert_eq!(code, 200, "{reply}");
}

#[test]
fn a_successor_taken_elsewhere_still_closes_the_landed_parent() {
    let mut db = open();
    register(&mut db);
    adaptive::publish(&db, true).unwrap();
    let (ids, mut req) = prepare(&mut db);
    assert_eq!(post(&mut db, "/stacks", &req, at(2.)).0, 200);
    req["action"] = json!("ready");
    assert_eq!(post(&mut db, "/stacks", &req, at(3.)).0, 200);
    db.execute(
        "UPDATE tickets SET status='closed' WHERE id=?1",
        [ids[1].as_str()],
    )
    .unwrap();
    let done = landed(ids[0].as_str(), "local_a", "landed");
    for _ in 0..2 {
        let (code, reply) = post(&mut db, "/landed", &done, at(12.));
        assert_eq!(code, 200, "{reply}");
    }
    let parent = tickets::load(&db, ids[0].as_str()).unwrap().unwrap();
    assert_eq!(parent.status, Status::Closed);
    req["action"] = json!("inspect");
    let (code, reply) = post(&mut db, "/stacks", &req, at(13.));
    assert_eq!(code, 200, "{reply}");
    assert_eq!(reply["gone"], true);
    req["action"] = json!("ready");
    assert_eq!(post(&mut db, "/stacks", &req, at(13.)).0, 409);
}

#[test]
fn a_released_parent_leaves_its_worker_a_gone_stack() {
    let mut db = open();
    register(&mut db);
    adaptive::publish(&db, true).unwrap();
    let (ids, mut req) = prepare(&mut db);
    assert_eq!(post(&mut db, "/stacks", &req, at(2.)).0, 200);
    let release = super::super::tests::release(ids[0].as_str(), "local_a");
    assert_eq!(post(&mut db, "/release", &release, at(3.)).0, 200);
    let child = tickets::load(&db, ids[1].as_str()).unwrap().unwrap();
    assert!(child.assignee.is_none());
    for action in ["inspect", "pause"] {
        req["action"] = json!(action);
        let (code, reply) = post(&mut db, "/stacks", &req, at(4.));
        assert_eq!(code, 200, "{reply}");
        assert_eq!(reply["gone"], true, "{reply}");
        assert!(reply["child"].is_null());
    }
}

#[test]
fn a_lost_successor_offer_does_not_transfer_an_unacknowledged_checkout() {
    let mut db = open();
    register(&mut db);
    adaptive::publish(&db, true).unwrap();
    let (ids, req) = prepare(&mut db);
    assert_eq!(post(&mut db, "/stacks", &req, at(2.)).0, 200);
    let mut done = landed(ids[0].as_str(), "local_a", "ordinary");
    done["defer_successor"] = json!(true);
    let (code, value) = post(&mut db, "/landed", &done, at(4.));
    assert_eq!(code, 200, "{value}");
    let next = tickets::load(&db, ids[1].as_str()).unwrap().unwrap();
    assert_eq!(next.status, Status::Open);
    assert!(next.assignee.is_none());
}
