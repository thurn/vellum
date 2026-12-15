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
