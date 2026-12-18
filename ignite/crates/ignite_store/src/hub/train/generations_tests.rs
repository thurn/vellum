//! A train's generation survives a hub restart and any publication that leaves what a train
//! needs alone, and every generation it does start is journaled with its cause.
//!
//! Release train 7 began generation 2 on an unchanged head at 2:56 PM on December 17, after
//! 1 hour 27 minutes of verification. The hub had restarted into new code, and the landing that
//! gave the new `iroh` family a CPU share let its dispatch manifest publish again. The new
//! policy differed from the old only in `rotation`, which says what the nightly rounds rotate
//! through, and the train's journal recorded nothing about why it started over.

use super::*;

fn generations(conn: &Connection) -> Vec<(u64, String)> {
    let mut select = conn
        .prepare("SELECT generation, cause FROM train_generations ORDER BY generation")
        .unwrap();
    select
        .query_map([], |row| {
            Ok((row.get::<_, i64>(0)? as u64, row.get::<_, String>(1)?))
        })
        .unwrap()
        .map(|row| row.unwrap())
        .collect()
}

/// The verifier's evidence for `pin` on `os`, as (required, passed) counts.
fn counts(conn: &Connection, pin: &Pin, os: Os) -> (usize, usize) {
    let evidence = train::evidence(conn, pin).unwrap();
    let evidence = evidence.iter().find(|e| e.platform == os).unwrap();
    (evidence.required.len(), evidence.passed.len())
}

#[test]
fn a_restarted_hub_and_a_nightly_only_publication_keep_the_generation_and_its_listing() {
    let path = ignite_core::test_files::temp_dir()
        .join(format!("train-generation-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut conn = hub::open(&path).unwrap();
    let pin = start(&mut conn);
    let os = Os::Linux;
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(os), NOW);
    let listed = report(&conn, &lease, os, true);
    send(&mut conn, &linux(), listed, NOW).unwrap();
    let hash = train::policy_hash::current(&conn, &policy(&conn).unwrap().unwrap()).unwrap();
    let before = counts(&conn, &pin, os);
    drop(conn);

    // The restarted hub opens the same database, and its dispatch manifest publishes the same
    // policy again, then one in which a new family joined the nightly rotation.
    let mut conn = hub::open(&path).unwrap();
    let mut published = policy(&conn).unwrap().unwrap();
    publish(&conn, &published).unwrap();
    published.rotation.insert("iroh".into());
    published.advisory_families.insert("iroh".into());
    published.matrix_minutes.insert("nightly".into(), 120);
    publish(&conn, &published).unwrap();
    assert_eq!(policy(&conn).unwrap().unwrap(), published);

    let active = train::status(&conn).unwrap().active.unwrap();
    assert_eq!(active.pin, pin);
    assert_eq!(active.phase, Phase::Verifying);
    assert_eq!(counts(&conn, &pin, os), before);
    assert_eq!(
        train::policy_hash::current(&conn, &published).unwrap(),
        hash,
        "evidence listed before the restart must still be accepted"
    );
    assert!(generations(&conn).is_empty());
    // The other verifier's round, leased after the restart, reports under the kept hash, and
    // the Linux evidence from before the restart still stands beside it.
    let lease = claim(&mut conn, &mac(), &pin, Operation::Verify(Os::Macos), NOW);
    assert_eq!(lease.pin, pin);
    let mut mac_report = report(&conn, &lease, Os::Macos, true);
    if let Action::Evidence { evidence, .. } = &mut mac_report {
        evidence.policy_hash = hash;
    }
    send(&mut conn, &mac(), mac_report, NOW).unwrap();
    assert_eq!(counts(&conn, &pin, os), before);
    assert_eq!(counts(&conn, &pin, Os::Macos), (1, 1));
    drop(conn);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn every_new_generation_is_journaled_with_its_cause() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);

    // A landing in the train reports a displaced catch the train must now pass.
    let checks = ["unit:displaced".parse().unwrap()];
    crate::hub::candidate_round::accept_catches(&conn, &pin.head, &checks, NOW).unwrap();
    // A publication that changes what a train needs names the fields it changed.
    let mut changed = policy(&conn).unwrap().unwrap();
    changed.builds.insert("compile".into());
    publish(&conn, &changed).unwrap();
    // An operator recuts the train.
    let current = train::status(&conn).unwrap().active.unwrap().pin;
    let tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .unwrap();
    train::remedies::apply(&tx, &current, Remedy::Recut, &linux(), "stuck listing", NOW).unwrap();
    tx.commit().unwrap();

    let current = train::status(&conn).unwrap().active.unwrap().pin;
    assert_eq!(current.generation, pin.generation + 3);
    assert_eq!(current.head, pin.head);
    let journaled = generations(&conn);
    let numbers: Vec<u64> = journaled
        .iter()
        .map(|(generation, _)| *generation)
        .collect();
    assert_eq!(numbers, [2, 3, 4]);
    assert!(journaled[0].1.contains("unit:displaced"), "{journaled:?}");
    assert_eq!(journaled[1].1, "the published policy changed builds");
    assert!(journaled[2].1.contains("stuck listing"), "{journaled:?}");

    // Every generation the train's timeline shows after the cut has its journal entry.
    let mut select = conn
        .prepare("SELECT DISTINCT generation FROM train_phases WHERE generation>1")
        .unwrap();
    let phases: Vec<u64> = select
        .query_map([], |row| row.get::<_, i64>(0))
        .unwrap()
        .map(|row| row.unwrap() as u64)
        .collect();
    assert_eq!(phases, numbers);

    // `ignite train show` carries them.
    let mut response = response_for(&changed);
    train::remedies::show(&conn, &changed, NOW, &mut response).unwrap();
    let shown: Vec<u64> = response
        .generations
        .iter()
        .map(|entry| entry.pin.generation)
        .collect();
    assert_eq!(shown, numbers);
}
