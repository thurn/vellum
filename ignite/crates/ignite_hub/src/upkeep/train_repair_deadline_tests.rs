use super::*;

#[test]
fn a_repair_that_would_invalidate_most_cached_verdicts_is_refused_past_the_deadline() {
    use ignite_core::protocol::hub::TrainRepairTarget;
    use ignite_core::tipround::shared::train::{
        Append, OwedAdaptation, OwedState, TrainId,
    };

    let clock = start();
    let conn = with_deadline(clock.now());
    let (mut conn, train, _) = setup_on(conn, clock.now());
    let mut keys = verdicts(
        &mut conn,
        &train.pin,
        &["ui:a", "ui:b", "ui:c", "unit:x"],
        true,
        clock.now(),
    )
    .1;
    let inherited = keys.remove(3);
    let fixes = vec![inherited.check.clone()];
    let request = |families: &[&str]| Append {
        reference: "refs/builds/cut".into(),
        target: TrainRepairTarget {
            pin: train.pin.clone(),
            source: None,
            defer_at: clock.now(),
        },
        ticket: "T1".parse().unwrap(),
        session: "cli-claude-01234567".parse().unwrap(),
        tree: "tree-01".parse().unwrap(),
        work: LandedWork::default(),
        touched_families: Some(families.iter().map(|f| (*f).to_owned()).collect()),
    };
    let refuse = |conn: &Connection, families: &[&str], at| {
        train::deadline::refuse_wide_repair(conn, &train, &request(families), &fixes, at)
    };
    let before = clock.now().plus_seconds(149.0 * 60.0);
    let past = clock.now().plus_seconds(150.0 * 60.0);

    assert!(
        refuse(&conn, &["ui"], before).is_ok(),
        "before the deadline"
    );
    assert!(
        refuse(&conn, &["unit"], past).is_ok(),
        "one of four verdicts is not more than a quarter"
    );
    let refused = refuse(&conn, &["ui"], past).unwrap_err().to_string();
    for text in [
        "past its deadline",
        "3 of the generation's 4 verdicts",
        "switches the failure off",
        "unit:x",
    ] {
        assert!(refused.contains(text), "{text}: {refused}");
    }

    let mut owing = train.clone();
    owing.owed.push(OwedAdaptation {
        train: TrainId(0),
        source: train.pin.head.clone(),
        ticket: "T2".parse().unwrap(),
        checks: vec![inherited],
        state: OwedState::Open,
    });
    train::deadline::refuse_wide_repair(&conn, &owing, &request(&["ui"]), &fixes, past).unwrap();

    // Each of these failures must stay on even with no product catch.
    for name in ["guarded:x", "unit:important", "compile:x"] {
        let mandatory = [name.parse().unwrap()];
        train::deadline::refuse_wide_repair(&conn, &train, &request(&["ui"]), &mandatory, past)
            .unwrap();
    }

    conn.execute(
        "INSERT INTO check_fix_outcomes (close_seq, check_name, ticket, at, outcome, source)
         VALUES (10, 'unit:x', 'T-old', '2026-11-01T00:00:00Z', 'product', 'regression')",
        [],
    )
    .unwrap();
    assert!(
        refuse(&conn, &["ui"], past).is_ok(),
        "a repair of a check with a product catch is accepted"
    );
}

fn with_deadline(now: ignite_core::time::Timestamp) -> Connection {
    use ignite_core::tipround::shared::{Policy, train::Settings};
    let conn = open_in_memory().unwrap();
    register(&conn, "m-1", now);
    conn.execute(
        "UPDATE machines SET train_version=?1",
        [ignite_core::tipround::shared::train::VERSION],
    )
    .unwrap();
    candidate_round::publish(
        &conn,
        &Policy {
            candidate: ignite_core::config::Candidate {
                enabled: true,
                canonical_hosts: [(Os::Linux, "m-1".into())].into(),
                ..ignite_core::config::Candidate::default()
            },
            train_version: Some(ignite_core::tipround::shared::train::VERSION),
            train: Some(Settings {
                reference: "refs/builds/cut".into(),
                interval_hours: 6,
                defer_after_minutes: 30,
                switch_off_unattributed: true,
                repair_after_verdicts: false,
                repair_silent_minutes: 0,
                deadline_minutes: 150,
                helpers: Vec::new(),
            }),
            protected: Some(["guarded".into(), "unit:important".into()].into()),
            builds: ["compile".into()].into(),
            ..Policy::default()
        },
    )
    .unwrap();
    conn
}
