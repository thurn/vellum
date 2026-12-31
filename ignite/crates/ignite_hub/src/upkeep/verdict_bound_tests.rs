//! Tests for the ticket upkeep files when a check family goes more than a day without a verdict
//! at `master`.

use rusqlite::{Connection, params};

use ignite_core::config::{Candidate, Os};
use ignite_core::fakes::FakeClock;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::Policy;
use ignite_core::tipround::shared::train::{FamilyVerdictAge, Settings, VERSION, VerdictAges};
use ignite_core::traits::Clock;
use ignite_store::hub::{self, candidate_round, tickets};

use super::super::clearing_kinds::Verdict;
use super::super::filing::Change;
use super::super::tests::start;
use super::{file, verdict};

const HOUR: f64 = 3600.0;

/// A hub whose published policy has a release train, when `train` is set.
fn hub(clock: &FakeClock, train: bool) -> Connection {
    let conn = hub::open_in_memory().unwrap();
    conn.execute(
        "INSERT INTO machines(id, name, os, cores, memory_mb, version, last_seen, train_version)
         VALUES ('m-1', 'verifier', 'macos', 8, 8192, 'x', ?1, ?2)",
        params![clock.now().to_string(), VERSION],
    )
    .unwrap();
    candidate_round::publish(
        &conn,
        &Policy {
            candidate: Candidate {
                enabled: true,
                canonical_hosts: [(Os::Macos, "verifier".into())].into(),
                ..Candidate::default()
            },
            train: train.then(|| Settings {
                reference: "refs/builds/cut".into(),
                interval_hours: 6,
                defer_after_minutes: 30,
                switch_off_unattributed: true,
                repair_after_verdicts: true,
                repair_silent_minutes: 0,
                deadline_minutes: 150,
                helpers: vec!["helper".into()],
            }),
            train_version: Some(VERSION),
            ..Policy::default()
        },
    )
    .unwrap();
    conn
}

/// Stores upkeep's hourly measurement, taken at `now`, with each family's oldest verdict
/// `hours` old.
fn measured(conn: &Connection, now: Timestamp, families: &[(&str, &str, f64)]) {
    let ages = VerdictAges {
        measured_at: now,
        families: families
            .iter()
            .map(|(family, check, hours)| FamilyVerdictAge {
                family: (*family).into(),
                check: format!("{family}:{check}").parse().unwrap(),
                newest: now.plus_seconds(-hours * HOUR),
                checks: 100,
            })
            .collect(),
    };
    conn.execute(
        "INSERT INTO meta (key, value) VALUES ('family_verdict_ages', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [serde_json::to_string(&ages).unwrap()],
    )
    .unwrap();
}

/// December 17: `script` had gone 54.9 hours and `client-interface` 25.9 hours without a verdict
/// at `master`, and `ignite train show` printed both, but no ticket owned either.
#[test]
fn each_family_past_a_day_files_one_ticket_until_it_runs_again() {
    let clock = start();
    let mut conn = hub(&clock, true);
    measured(
        &conn,
        clock.now(),
        &[
            ("script", "kaito", 54.9),
            ("client-interface", "stony-silence", 25.9),
            ("rust", "fresh", 3.0),
        ],
    );
    let filed = file(&mut conn, clock.now()).unwrap();
    assert_eq!(filed.len(), 2);
    let script = tickets::load(&conn, &filed[0].ticket).unwrap().unwrap();
    assert_eq!(
        script.title,
        "`script` has no verdict at master for over 24 hours"
    );
    assert!(script.body.contains("`script:kaito`"), "{}", script.body);
    assert!(script.body.contains("54.9 hours"), "{}", script.body);
    assert!(script.body.contains("Pacific"), "{}", script.body);
    assert_eq!(verdict(&conn, "script").unwrap(), Verdict::Present);

    // An hour later the same check is oldest: the open tickets gain nothing.
    clock.advance(HOUR);
    measured(
        &conn,
        clock.now(),
        &[
            ("script", "kaito", 55.9),
            ("client-interface", "stony-silence", 26.9),
        ],
    );
    let again = file(&mut conn, clock.now()).unwrap();
    assert!(again.iter().all(|filed| filed.change == Change::Unchanged));
    assert_eq!(again[0].ticket, filed[0].ticket);

    // The sweep reaches `script`: its ticket clears, and the other stays.
    measured(
        &conn,
        clock.now(),
        &[
            ("script", "kaito", 2.0),
            ("client-interface", "stony-silence", 27.0),
        ],
    );
    assert_eq!(file(&mut conn, clock.now()).unwrap().len(), 1);
    assert!(matches!(
        verdict(&conn, "script").unwrap(),
        Verdict::Cleared(_)
    ));
    assert_eq!(
        verdict(&conn, "client-interface").unwrap(),
        Verdict::Present
    );
}

/// December 30, 2026: the `client-autoplay` ticket reopened 7 minutes after its fix landed,
/// because the measurement named another check with the same wait.
#[test]
fn a_landed_fix_gets_time_to_work_before_its_ticket_reopens() {
    let clock = start();
    let mut conn = hub(&clock, true);
    measured(&conn, clock.now(), &[("autoplay", "doomsday", 24.3)]);
    let ticket = file(&mut conn, clock.now()).unwrap().remove(0).ticket;
    conn.execute(
        "UPDATE tickets SET status = 'closed', closed_at = ?2 WHERE id = ?1",
        params![ticket, clock.now().to_string()],
    )
    .unwrap();

    clock.advance(HOUR);
    measured(&conn, clock.now(), &[("autoplay", "fish", 25.3)]);
    assert!(file(&mut conn, clock.now()).unwrap().is_empty());

    // The fix did not help: the ticket comes back even if the same check is still the oldest.
    clock.advance(7.0 * HOUR);
    measured(&conn, clock.now(), &[("autoplay", "doomsday", 32.3)]);
    let again = file(&mut conn, clock.now()).unwrap();
    assert_eq!(again[0].ticket, ticket);
    assert_eq!(again[0].change, Change::Reopened);

    clock.advance(HOUR);
    measured(&conn, clock.now(), &[("autoplay", "fish", 33.3)]);
    let open = file(&mut conn, clock.now()).unwrap();
    assert_eq!(open[0].change, Change::Unchanged);
}

#[test]
fn nothing_is_filed_without_a_train() {
    let clock = start();
    let mut conn = hub(&clock, false);
    measured(&conn, clock.now(), &[("script", "kaito", 54.9)]);
    assert!(file(&mut conn, clock.now()).unwrap().is_empty());
}
