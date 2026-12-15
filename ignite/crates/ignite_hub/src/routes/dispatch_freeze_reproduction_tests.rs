//! A freeze repair can land while the verifier still has the failing batch open.

use super::*;

fn observe(recovery: &mut Recovery, name: &str) {
    let report = serde_json::from_value(json!({
        "commit": REPAIRED,
        "checks": [{"check": name, "hash": "ac".repeat(32), "platform": null}]
    }))
    .unwrap();
    tips::note_check_failures(&mut recovery.conn, &report).unwrap();
}

fn land_during_verification(hash: &str, session: &str) -> Recovery {
    let mut recovery = Recovery::new();
    observe(&mut recovery, REGRESSION_CHECK);
    recovery.clock.advance(30.0);
    let now = recovery.clock.now().to_string();
    recovery
        .conn
        .execute(
            "INSERT INTO records (id, machine, ticket, session, verb, class, queued_s, wall_s,
         cpu_s, peak_mb, commit_sha, ignite, at)
         VALUES (1, 'm-1', ?1, ?2, 'test', 'agent', 0, 1, 1, 10, ?3, 'test', ?4)",
            params![recovery.ticket, session, REPAIRED, now],
        )
        .unwrap();
    recovery.conn.execute(
        "INSERT INTO results (check_name, hash, platform, outcome, machine, record, at, last_lookup)
         VALUES (?1, ?2, '', 'fail', 'm-1', 1, ?3, ?3)",
        params![REGRESSION_CHECK, hash, now],
    ).unwrap();
    recovery.clock.advance(30.0);
    let ticket = recovery.ticket.clone();
    let (status, reply) = recovery.post("/landed", &landed(&ticket, OWNER, "fix: the tip"));
    assert_eq!(status, 200, "{reply}");
    assert_eq!(recovery.post("/claims", &claim(&ticket, OWNER)).0, 200);
    recovery
}

#[test]
fn a_reproduced_failure_can_await_the_landing_before_a_regression_is_filed() {
    let mut recovery = land_during_verification(&"ac".repeat(32), OWNER);
    // A later cache write must not erase what the worker reproduced.
    recovery.conn.execute("DELETE FROM results", []).unwrap();
    let (status, reply) = recovery.park();
    assert_eq!(status, 200, "{reply}");
    recovery.assert_parked();

    observe(&mut recovery, "unit:independent");
    recovery.assert_claimable();
}

#[test]
fn a_recovery_landing_cannot_cover_other_inputs_or_another_workers_run() {
    assert_eq!(
        land_during_verification(&"bd".repeat(32), OWNER).park().0,
        409
    );
    assert_eq!(
        land_during_verification(&"ac".repeat(32), REPAIR_OWNER)
            .park()
            .0,
        409
    );
}
