use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, InputHash};
use ignite_core::protocol::hub::ResultKey;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{
    Evidence, LandingGroup, Mutation, Operation, Phase, Pin, Record, RoundOutcome,
};
use rusqlite::{Connection, Transaction, TransactionBehavior, params};

use super::super::{
    Completion, Intent, claim, intent, observe, save_evidence, save_round, set_phase, start,
};
use super::{Verdict, evidence_counts, family_checks, phases, rounds, summaries};
use crate::{Result, hub, migrate};

fn json(value: &impl serde::Serialize) -> String {
    serde_json::to_string(value).unwrap()
}

fn at(seconds: f64) -> Timestamp {
    Timestamp::EPOCH.plus_seconds(seconds)
}

fn sha(text: &str) -> Commit {
    Commit::new(text).unwrap()
}

fn key(check: &str) -> ResultKey {
    ResultKey {
        check: CheckName::new(check).unwrap(),
        hash: InputHash::new("a".repeat(64)).unwrap(),
        platform: Some(Os::Linux),
    }
}

fn write<T>(conn: &mut Connection, f: impl FnOnce(&Transaction<'_>) -> Result<T>) -> T {
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    let result = f(&tx).unwrap();
    tx.commit().unwrap();
    result
}

fn group() -> LandingGroup {
    LandingGroup {
        receipt: sha("cccc"),
        accepted_at: at(0.),
        commits: vec![sha("cccc")],
        tickets: vec![("T1".parse().unwrap(), None)],
        dependents: vec![],
    }
}

/// A train cut at 10 s whose cut was pushed at 20 s, so it verifies from then.
fn verifying(conn: &mut Connection) -> Pin {
    write(conn, |tx| {
        let pin = start(tx, &sha("aaaa"), at(0.), &sha("bbbb"), &[group()], at(10.))?.pin;
        let mutation = Mutation {
            lease: claim(
                tx,
                &pin,
                &Operation::Cut,
                &"m-1".parse().unwrap(),
                at(20.),
                at(80.),
            )?,
            operation: Operation::Cut,
            expected_ref: None,
            target: sha("bbbb"),
        };
        assert_eq!(intent(tx, &mutation, at(20.))?, Intent::New);
        let remote = Some(sha("bbbb"));
        assert_eq!(
            observe(
                tx,
                &mutation.lease,
                &mutation.id(),
                remote.as_ref(),
                at(20.)
            )?,
            Completion::Finalized
        );
        Ok(pin)
    })
}

fn evidence(pin: &Pin) -> Evidence {
    Evidence {
        pin: pin.clone(),
        platform: Os::Linux,
        policy_hash: InputHash::new("c".repeat(64)).unwrap(),
        listing_complete: true,
        required: vec![key("unit:b"), key("unit:a"), key("lint:x")],
        passed: vec![key("unit:a")],
        failed: vec![key("lint:x")],
        dropped_witnesses: vec![],
        deferred: Vec::new(),
        incomplete: Vec::new(),
        failed_listings: Vec::new(),
        listing_failures: std::collections::BTreeMap::new(),
    }
}

fn round(pin: &Pin, start: f64, end: f64) -> RoundOutcome {
    RoundOutcome {
        pin: pin.clone(),
        platform: Os::Linux,
        started_at: at(start),
        ended_at: at(end),
        ran: 2,
        cached: 0,
        verdicts: 2,
        error: None,
        waiting: None,
    }
}

#[test]
fn a_train_keeps_its_phases_every_round_and_its_evidence_by_family() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = verifying(&mut conn);
    write(&mut conn, |tx| {
        let lease = claim(
            tx,
            &pin,
            &Operation::Verify(Os::Linux),
            &"m-1".parse().unwrap(),
            at(30.),
            at(90.),
        )?;
        save_round(tx, &round(&pin, 25., 30.))?;
        save_evidence(tx, &lease, &evidence(&pin), at(40.))?;
        save_round(tx, &round(&pin, 35., 45.))?;
        set_phase(tx, &lease, Phase::Repairing, at(50.))
    });

    let record: Record = super::super::record(&conn, pin.train).unwrap().unwrap();
    let logged: Vec<_> = phases(&conn, &record)
        .unwrap()
        .into_iter()
        .map(|entry| (entry.phase, entry.at, entry.inferred))
        .collect();
    assert_eq!(
        logged,
        [
            (Phase::Preparing, at(10.), false),
            (Phase::Verifying, at(20.), false),
            (Phase::Repairing, at(50.), false),
        ]
    );
    // The status keeps only the last round of a platform; the log keeps both.
    let kept: Vec<_> = rounds(&conn, pin.train)
        .unwrap()
        .into_iter()
        .map(|round| round.started_at)
        .collect();
    assert_eq!(kept, [at(25.), at(35.)]);

    let counts = evidence_counts(&conn, pin.train).unwrap();
    assert_eq!(counts.len(), 1);
    assert_eq!(counts[0].head, sha("bbbb"));
    assert_eq!((counts[0].required, counts[0].passed), (3, 1));
    assert_eq!(counts[0].failed, [key("lint:x")]);
    let families: Vec<_> = counts[0]
        .families
        .iter()
        .map(|f| {
            (
                f.family.as_str(),
                f.required,
                f.passed,
                f.failed,
                f.missing.clone(),
            )
        })
        .collect();
    assert_eq!(
        families,
        [
            ("lint", 1, 0, 1, vec![]),
            ("unit", 2, 1, 0, vec!["unit:b".to_owned()]),
        ]
    );
    let unit: Vec<_> = family_checks(&conn, &pin, Os::Linux, "unit")
        .unwrap()
        .into_iter()
        .map(|(key, verdict)| (key.check.as_str().to_owned(), verdict))
        .collect();
    assert_eq!(
        unit,
        [
            ("unit:b".to_owned(), Verdict::Missing),
            ("unit:a".to_owned(), Verdict::Passed),
        ]
    );

    let listed = summaries(&conn).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!((listed[0].groups, listed[0].tickets), (1, 1));
    assert_eq!(listed[0].failed_checks, 1);
    assert_eq!(listed[0].shipped_at, None);
}

#[test]
fn upgrading_summarizes_old_evidence_and_infers_phases_from_the_journal() {
    let uri = format!(
        "file:train-timeline-{}?mode=memory&cache=shared",
        std::process::id()
    );
    let _keeper = Connection::open(&uri).unwrap();
    let old = &hub::MIGRATIONS[..113];
    let mut conn = Connection::open(&uri).unwrap();
    migrate::apply(&mut conn, old).unwrap();
    let pin = Pin {
        train: ignite_core::tipround::shared::train::TrainId(1),
        generation: 1,
        head: sha("bbbb"),
    };
    let record = Record {
        pin: pin.clone(),
        expected_master: sha("aaaa"),
        cutoff: at(0.),
        cut: sha("bbbb"),
        started_at: at(10.),
        phase: Phase::Verifying,
        blocked: None,
        verification_blocks: std::collections::BTreeMap::new(),
        broken_build: None,
        first_failure_at: None,
        defer_at: None,
        escalate_at: at(3600.),
        exclusion_conflict: None,
        owed: Vec::new(),
        retired: false,
    };
    conn.execute(
        "INSERT INTO train_records(id,record_json) VALUES(1,?1)",
        [json(&record)],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO train_evidence(train,generation,platform,evidence_json) VALUES(1,1,'linux',?1)",
        [json(&evidence(&pin))],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO train_rounds(train,generation,platform,ended_at,outcome_json)
         VALUES(1,1,'linux',?1,?2)",
        params![at(30.).to_string(), json(&round(&pin, 25., 30.))],
    )
    .unwrap();
    drop(conn);
    let mut conn = Connection::open(&uri).unwrap();
    migrate::apply(&mut conn, hub::MIGRATIONS).unwrap();

    let counts = evidence_counts(&conn, pin.train).unwrap();
    assert_eq!(counts[0].families.len(), 2);
    assert_eq!(rounds(&conn, pin.train).unwrap().len(), 1);
    // No phase was logged and no Git effect finished, so only the start is known.
    let inferred = phases(&conn, &record).unwrap();
    assert_eq!(inferred.len(), 1);
    assert!(inferred[0].inferred);
    assert_eq!(inferred[0].at, at(10.));
}
