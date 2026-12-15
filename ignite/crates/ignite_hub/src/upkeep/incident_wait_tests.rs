use super::*;

#[test]
fn an_exact_pass_withdraws_a_reservation_before_it_can_be_replayed() {
    let clock = start();
    let (mut conn, id) = replacement(clock.now(), "cccc");
    clock.advance(STALE + 1.);
    let ask = free("m-1", &["next"]);
    assert_eq!(post(&mut conn, "/next", &ask, clock.now()).1["ticket"], id);
    clock.advance(1.);
    pass_check(&conn, "dddd", "unit:socket", "linux", clock.now());
    assert_eq!(
        post(&mut conn, "/next", &ask, clock.now()).1,
        serde_json::Value::Null
    );
    assert!(
        fleet::reservation_for_worker(&conn, "m-1", "next")
            .unwrap()
            .is_none()
    );
}

#[test]
fn recovering_the_local_build_frees_its_diagnostic_machine_pin() {
    use crate::routes::dispatch::tests::{claim, release};
    let clock = start();
    let mut conn = hub();
    conn.execute(
        "INSERT INTO machines(id,name,os,cores,memory_mb,version,last_seen)
         VALUES ('m-1','local','linux',4,4000,'test',?1)",
        [clock.now().to_string()],
    )
    .unwrap();
    let mut block = failed_check("unit:socket");
    block.infrastructure = true;
    block.cause = "machine build failure for tests on local".into();
    pin(&mut conn, &["bbbb"], clock.now());
    block_with(&mut conn, "bbbb", block, clock.now());
    let mut upkeep = Upkeep::new(None).unwrap();
    let id = upkeep
        .pass(&mut conn, clock.now())
        .unwrap()
        .tickets_filed
        .remove(0);
    assert_eq!(
        post(&mut conn, "/claims", &claim(&id, "owner"), clock.now()).0,
        200
    );
    let mut request = release(&id, "owner");
    request["needs"] = "local".into();
    assert_eq!(post(&mut conn, "/release", &request, clock.now()).0, 200);
    let pinned = |conn: &Connection| {
        ticket(conn, &id)
            .labels
            .iter()
            .any(|l| l == "machine:local")
    };
    assert!(pinned(&conn));
    clock.advance(60.);
    pin(&mut conn, &["bbbb", "cccc"], clock.now());
    clock.advance(60.);
    pass_check(&conn, "cccc", "unit:other", "linux", clock.now());
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert!(pinned(&conn));
    clock.advance(60.);
    pass_check(&conn, "cccc", "unit:socket", "linux", clock.now());
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert!(!pinned(&conn));
    assert_eq!(ticket(&conn, &id).status, Status::Open);
    conn.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at) VALUES ('bbbb','cccc',?1)",
        [clock.now().to_string()],
    )
    .unwrap();
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(ticket(&conn, &id).status, Status::Closed);
}

#[test]
fn an_inherited_failure_waits_only_while_the_repair_is_being_verified() {
    let clock = start();
    let (mut conn, id) = replacement(clock.now(), "cccc");
    let mut upkeep = Upkeep::new(None).unwrap();
    clock.advance(STALE - 60.);
    pass_check(&conn, "dddd", "unit:other", "linux", clock.now());
    clock.advance(61.);
    let ask = free("m-1", &["next"]);
    assert_eq!(
        post(&mut conn, "/next", &ask, clock.now()).1,
        serde_json::Value::Null
    );
    upkeep.pass(&mut conn, clock.now()).unwrap();
    let live = incidents::current(&conn).unwrap().unwrap();
    assert_eq!(live.view.obstacles, [failed_check("unit:socket")]);
    clock.advance(STALE - 61.);
    assert_eq!(clock.now(), live.view.deadline);
    assert_eq!(post(&mut conn, "/next", &ask, clock.now()).1["ticket"], id);
}

#[test]
fn a_repair_cannot_cover_a_different_unowned_failure() {
    let now = start().now();
    let mut conn = hub();
    pin(&mut conn, &["bbbb"], now);
    let reg = open_regression(&mut conn, "unit:socket", now);
    fixture::land_regression(&conn, &reg, "cccc", now.plus_seconds(10.));
    let report = Command::Blocked {
        commit: sha("bbbb"),
        platform: Os::Linux,
        broken_build: false,
        omitted: 0,
        obstacles: vec![failed_check("unit:socket"), failed_check("unit:other")],
    };
    candidate_round::apply(&mut conn, &report, now.plus_seconds(20.)).unwrap();
    let later = now.plus_seconds(30.);
    pin(&mut conn, &["bbbb", "cccc", "dddd"], later);
    let report = Upkeep::new(None).unwrap().pass(&mut conn, later).unwrap();
    let incident = ticket(&conn, &report.tickets_filed[0]);
    assert!(incident.body.contains("unit:other"));
    assert!(!incident.body.contains("unit:socket"));
}

#[test]
fn a_peer_failure_ends_the_wait_before_the_round_finishes() {
    let now = start().now();
    let mut conn = hub();
    let check = "unit:socket";
    pin(&mut conn, &["bbbb"], now);
    let reg = open_regression(&mut conn, check, now);
    fixture::land_regression(&conn, &reg, "cccc", now.plus_seconds(10.));
    block_with(
        &mut conn,
        "bbbb",
        failed_check(check),
        now.plus_seconds(20.),
    );
    let mut policy = candidate_round::policy(&conn).unwrap().unwrap();
    policy
        .candidate
        .canonical_hosts
        .insert(Os::Macos, "peer".into());
    candidate_round::publish(&conn, &policy).unwrap();
    let later = now.plus_seconds(30.);
    pin(&mut conn, &["bbbb", "cccc"], later);
    let mut upkeep = Upkeep::new(None).unwrap();
    assert!(
        upkeep
            .pass(&mut conn, later)
            .unwrap()
            .tickets_filed
            .is_empty()
    );
    block_with(&mut conn, "cccc", failed_check(check), later);
    let live = incidents::current(&conn).unwrap().unwrap();
    assert!(live.running);
    assert_eq!(live.pending_obstacles(), [failed_check(check)]);
    assert_eq!(
        upkeep.pass(&mut conn, later).unwrap().tickets_filed.len(),
        1
    );
}

#[test]
fn an_agent_pass_cannot_clear_the_failure_or_extend_the_deadline() {
    let now = start().now();
    let (mut conn, _) = replacement(now, "dddd");
    let later = now.plus_seconds(90.);
    pass_check(&conn, "dddd", "unit:socket", "linux", later);
    conn.execute("UPDATE records SET class='agent', verb='test'", [])
        .unwrap();
    Upkeep::new(None).unwrap().pass(&mut conn, later).unwrap();
    let live = incidents::current(&conn).unwrap().unwrap();
    assert_eq!(live.view.obstacles, [failed_check("unit:socket")]);
    assert_eq!(live.view.deadline, now.plus_seconds(STALE));
}

#[test]
fn a_repair_outside_the_pin_cannot_delay_recovery() {
    let now = start().now();
    let mut conn = hub();
    pin(&mut conn, &["bbbb"], now);
    let reg = open_regression(&mut conn, "unit:socket", now);
    block_with(&mut conn, "bbbb", failed_check("unit:socket"), now);
    fixture::land_regression(&conn, &reg, "dddd", now.plus_seconds(10.));
    let later = now.plus_seconds(20.);
    pin(&mut conn, &["bbbb", "cccc"], later);
    let report = Upkeep::new(None).unwrap().pass(&mut conn, later).unwrap();
    assert_eq!(report.tickets_filed.len(), 1);
}
