use std::collections::BTreeMap;

use ignite_core::protocol::hub::FixOutcome;
use ignite_core::time::Timestamp;
use rusqlite::Connection;

use super::{KEEP_DAYS, prune};
use crate::hub::replay::{Control, project};
use crate::hub::{self, fix_outcomes};

fn time(text: &str) -> Timestamp {
    text.parse().unwrap()
}

/// What upkeep deletes within 35 days: every cached result and every day of run counts.
fn prune_caches(db: &Connection) {
    db.execute_batch("DELETE FROM results; DELETE FROM records; DELETE FROM check_run_days;")
        .unwrap();
}

fn close(db: &Connection, ticket: &str, gate: &[&str], outcome: FixOutcome, now: &str) {
    let landing = fix_outcomes::LandingFix {
        outcome,
        gate: gate
            .iter()
            .map(|check| (check.parse().unwrap(), FixOutcome::Product))
            .collect::<BTreeMap<_, _>>(),
        commit: None,
        prior_commits: Vec::new(),
    };
    fix_outcomes::record_close(db, ticket, 1, time(now), Some(&landing)).unwrap();
}

#[test]
fn a_gate_repair_keeps_its_failure_window_and_stage_after_the_caches_are_pruned() {
    let db = hub::open_in_memory().unwrap();
    db.execute_batch(
        "
        INSERT INTO tickets(id,title,created_at,created_by,updated_at,version,metadata) VALUES
        ('T1234','fix','2026-11-01T00:00:00.000Z','tester','2026-11-01T00:00:00.000Z',1,'{}');
        INSERT INTO records(id,machine,ticket,verb,class,queued_s,wall_s,cpu_s,peak_mb,ignite,at)
        VALUES(1,'m','T1234','gate','land',0,1,1,1,'abcd','2026-11-02T00:00:00.000Z');
        INSERT INTO results(check_name,hash,outcome,machine,record,at,last_lookup)
        VALUES('a:slow','a','fail','m',1,'2026-11-02T00:00:01.000Z','');
        INSERT INTO check_run_days VALUES
        ('2026-10-30','a:slow','gate',1,0,1),('2026-10-30','a:fast','gate',1,0,3);",
    )
    .unwrap();
    close(
        &db,
        "T1234",
        &["a:slow"],
        FixOutcome::None,
        "2026-11-03T00:00:00.000Z",
    );
    prune_caches(&db);
    let replay = project(&db, Timestamp::EPOCH, time("2026-12-01T00:00:00.000Z")).unwrap();
    let [row] = replay.rows.as_slice() else {
        panic!("expected one repair, got {:?}", replay.rows)
    };
    assert_eq!(row.failed, Some(time("2026-11-02T00:00:01.000Z")));
    assert_eq!(row.control, Some(Control::Gate));
    let prior = row.prior.unwrap();
    assert!(prior.gate && !prior.candidate);
    // The family's two checks tie on value and rank by name, so the slow one comes second:
    // 3 + 1 seconds plus half a second of listing overhead each.
    assert!((prior.through_seconds.unwrap() - 5.).abs() < 1e-9);
}

#[test]
fn a_regression_not_yet_promoted_is_kept_as_a_candidate_catch_for_sixty_days() {
    let db = hub::open_in_memory().unwrap();
    db.execute_batch("
        INSERT INTO tickets(id,title,created_at,created_by,updated_at,version,metadata) VALUES
        ('T5678','fix','2026-11-03T00:00:00.000Z','tester','2026-11-03T00:00:00.000Z',1,'{}');
        INSERT INTO regressions(check_name,ticket,first_bad,last_good,state)
        VALUES('a:slow','T5678','bbbb','aaaa','open');
        INSERT INTO records(id,machine,commit_sha,verb,class,queued_s,wall_s,cpu_s,peak_mb,ignite,at)
        VALUES(1,'m','bbbb','test','tip',0,1,1,1,'abcd','2026-11-02T00:00:00.000Z');
        INSERT INTO results(check_name,hash,outcome,machine,record,at,last_lookup)
        VALUES('a:slow','a','fail','m',1,'2026-11-02T00:00:01.000Z','');").unwrap();
    let closed = time("2026-11-04T00:00:00.000Z");
    close(
        &db,
        "T5678",
        &[],
        FixOutcome::Product,
        "2026-11-04T00:00:00.000Z",
    );
    prune_caches(&db);
    let day = 86_400.0;
    assert_eq!(
        prune(&db, closed.plus_seconds((KEEP_DAYS - 1.) * day)).unwrap(),
        0
    );
    let replay = project(&db, Timestamp::EPOCH, closed).unwrap();
    let [row] = replay.rows.as_slice() else {
        panic!("expected one repair, got {:?}", replay.rows)
    };
    assert_eq!(row.episode, "commit-bbbb");
    assert_eq!(row.failed, Some(time("2026-11-02T00:00:01.000Z")));
    assert_eq!(row.control, Some(Control::Candidate));
    assert!(row.prior.is_none());
    // Past its retention the evidence is gone, and the replay is back to the empty caches.
    assert_eq!(
        prune(&db, closed.plus_seconds((KEEP_DAYS + 1.) * day)).unwrap(),
        1
    );
    let replay = project(&db, Timestamp::EPOCH, closed).unwrap();
    assert!(replay.rows[0].failed.is_none() && replay.rows[0].control.is_none());
}
