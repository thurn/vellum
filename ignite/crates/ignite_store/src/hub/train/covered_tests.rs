//! One nomination for every landing that one revert undid for one failure, and the
//! unconfirmed candidates that the conflict advice lists.

use super::*;
use serde_json::json;

fn landed(tx: &Transaction<'_>, ticket: &str, commit: &str, files: &[&str]) -> Result<()> {
    let work = json!({"commits": [commit], "files": files, "note": ""});
    tx.execute(
        "INSERT INTO tickets(id,title,status,created_at,created_by,updated_at,version,landed_at,landed)
         VALUES (?1,'Work','closed',?2,'agent',?2,1,?2,?3)",
        params![ticket, NOW.to_string(), work.to_string()],
    )?;
    Ok(())
}

/// Train 2's cut holds `cccc` and two landings that the same revert undid for the same failure
/// (`c1c1`, `c2c2`), one that it undid for another failure (`c3c3`), and then the fix.
fn cut(conn: &mut Connection) -> (Pin, Lease) {
    let pin = write(conn, |tx| {
        let members = ["cccc", "c1c1", "c2c2", "c3c3", "bbbb"].map(group);
        let pin = start(tx, &sha("aaaa"), NOW, &sha("bbbb"), &members, NOW)?.pin;
        finish(tx, &change(tx, &pin, Operation::Cut, None, "bbbb")?)?;
        Ok(pin)
    })
    .unwrap();
    let decision = |source: &str, owner: &str, evidence| Disposition {
        pin: pin.clone(),
        source: sha(source),
        train: BranchDisposition::Removed(sha("dddd")),
        staging: BranchDisposition::Retained,
        owner: owner.parse().unwrap(),
        evidence,
        verified_replacement: None,
    };
    let decisions = [
        decision("cccc", "T3", vec![key()]),
        decision("c1c1", "T4", vec![key()]),
        decision("c2c2", "T3", vec![key()]),
        decision("c3c3", "T5", vec![second_check()]),
    ];
    write(conn, |tx| {
        for d in &decisions {
            let lease = acquire(tx, &pin, &Operation::Exclude(d.source.clone()))?;
            save_disposition(tx, &lease, d, true, NOW)?;
        }
        let verify = acquire(tx, &pin, &Operation::Verify(Os::Linux))?;
        set_phase(tx, &verify, Phase::Promoting, NOW)?;
        let mut promote = change(tx, &pin, Operation::Promote, Some(sha("aaaa")), "eeee")?;
        promote.target = pin.head.clone();
        finish(tx, &promote)?;
        finish(
            tx,
            &change(tx, &pin, Operation::Reconcile, Some(sha("eeee")), "ffff")?,
        )?;
        for owner in ["T3", "T4", "T5"] {
            tx.execute(
                "INSERT INTO tickets(id,title,status,created_at,created_by,updated_at,version)
                 VALUES (?1,'Owner','open',?2,'agent',?2,1)",
                [owner, &NOW.to_string()],
            )?;
        }
        landed(tx, "L1", "cccc", &["src/a", "src/b"])?;
        for (ticket, commit, file) in [
            ("L2", "a1a1", "src/a"),
            ("L3", "a2a2", "src/b"),
            ("L4", "a3a3", "src/other"),
            ("L5", "a4a4", "src/a"),
            ("L6", "a5a5", "src/a"),
            ("L7", "a6a6", "src/a"),
            ("L8", "a7a7", "src/a"),
        ] {
            landed(tx, ticket, commit, &[file])?;
        }
        Ok(())
    })
    .unwrap();
    let members: Vec<_> = [
        "cccc", "c1c1", "c2c2", "c3c3", "a1a1", "a2a2", "a3a3", "a4a4", "a5a5", "a6a6", "a7a7",
    ]
    .map(group)
    .into();
    let next = write(conn, |tx| {
        let later = NOW.plus_seconds(30.0);
        let next = start(tx, &pin.head, later, &sha("a7a7"), &members, later)?;
        finish(tx, &change(tx, &next.pin, Operation::Cut, None, "a7a7")?)?;
        Ok(next.pin)
    })
    .unwrap();
    let lease = write(conn, |tx| {
        acquire(tx, &next, &Operation::Exclude(sha("cccc")))
    })
    .unwrap();
    (next, lease)
}

fn conflict(conn: &mut Connection, lease: &Lease) -> String {
    let mut tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    nomination::conflicted(&mut tx, lease, &sha("cccc"), "conflict", NOW).unwrap();
    tx.commit().unwrap();
    status(conn).unwrap().active.unwrap().blocked.unwrap()
}

#[test]
fn the_advice_lists_five_later_landings_of_the_same_files_as_unconfirmed() {
    let mut conn = hub::open_in_memory().unwrap();
    let (_, lease) = cut(&mut conn);
    let advice = conflict(&mut conn, &lease);
    let (_, list) = advice.split_once("Unconfirmed:").unwrap();
    let listed: Vec<_> = list
        .lines()
        .filter_map(|line| line.strip_prefix("- "))
        .filter_map(|line| line.split(' ').next())
        .collect();
    assert_eq!(listed, ["a7a7", "a6a6", "a5a5", "a4a4", "a2a2"]);
}

#[test]
fn one_nomination_covers_every_landing_the_revert_undid_for_the_same_failure() {
    let mut conn = hub::open_in_memory().unwrap();
    let (pin, lease) = cut(&mut conn);
    conflict(&mut conn, &lease);
    let remedy = Remedy::Nominate {
        source: sha("cccc"),
        receipt: sha("a7a7"),
        owner: "T3".parse().unwrap(),
    };
    let m = "m-1".parse().unwrap();
    let record = write(&mut conn, |tx| {
        remedies::apply(tx, &pin, remedy, &m, "a7a7 rewrote it", NOW)
    })
    .unwrap();
    assert_eq!(record.exclusion_conflict, None);
    let (_, journaled) = journal::entries(&conn, pin.train).unwrap();
    assert_eq!(journaled.len(), 3);
    let plan = restoration::plan(&conn, pin.train).unwrap();
    assert_eq!(plan.rechecks(), [key(), key(), key()]);
    // `c3c3` failed another check, so the train still has to exclude it.
    assert_eq!(plan.operation(), Some(Operation::Exclude(sha("c3c3"))));

    write(&mut conn, |tx| {
        let undo = acquire(tx, &pin, &Operation::Exclude(sha("c3c3")))?;
        let mut mutation = change(
            tx,
            &pin,
            Operation::Exclude(sha("c3c3")),
            Some(sha("a7a7")),
            "b1b1",
        )?;
        mutation.lease = undo;
        finish(tx, &mutation)
    })
    .unwrap();
    let record = status(&conn).unwrap().active.unwrap();
    let passes = Evidence {
        pin: record.pin.clone(),
        platform: Os::Linux,
        policy_hash: InputHash::new("c".repeat(64)).unwrap(),
        listing_complete: true,
        required: vec![key()],
        passed: vec![key()],
        failed: vec![],
        dropped_witnesses: vec![],
        deferred: Vec::new(),
        incomplete: Vec::new(),
        failed_listings: Vec::new(),
        listing_failures: std::collections::BTreeMap::new(),
    };
    write(&mut conn, |tx| {
        restoration::verified(tx, &record, &[passes])
    })
    .unwrap();
    let excluded: Vec<_> = exclusions(&conn)
        .unwrap()
        .into_iter()
        .map(|d| d.source)
        .collect();
    assert_eq!(excluded, [sha("c3c3")]);
}
