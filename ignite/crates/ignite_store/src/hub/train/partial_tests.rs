use ignite_core::config::Os;
use ignite_core::ids::{CheckName, InputHash};
use ignite_core::protocol::hub::ResultKey;
use ignite_core::tipround::shared::train::partial::Part;
use ignite_core::tipround::shared::train::{Evidence, Operation};

use super::super::tests::{NOW, acquire, key, verifying, write};
use super::super::{report, save_evidence};
use super::*;
use crate::hub;

fn policy() -> InputHash {
    InputHash::new("c".repeat(64)).unwrap()
}

fn other() -> ResultKey {
    ResultKey {
        check: CheckName::new("unit:other").unwrap(),
        ..key()
    }
}

fn part(required: Vec<ResultKey>, passed: Vec<ResultKey>) -> Part {
    Part {
        policy_hash: policy(),
        required,
        passed,
    }
}

#[test]
fn posted_parts_grow_the_evidence_and_the_final_report_still_lands() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = write(&mut conn, verifying).unwrap();
    let lease = write(&mut conn, |tx| {
        acquire(tx, &pin, &Operation::Verify(Os::Linux))
    })
    .unwrap();
    let at = |s| NOW.plus_seconds(s);
    let post = |conn: &mut rusqlite::Connection, part: &Part, now| {
        write(conn, |tx| save(tx, &lease, Os::Linux, part, &policy(), now))
    };
    let progress = |conn: &rusqlite::Connection, now| {
        report(conn, None, now)
            .unwrap()
            .unwrap()
            .progress
            .into_iter()
            .find(|p| p.platform == Os::Linux)
    };

    // The round lists its obligations, then posts a pass, then posts only to say it is alive.
    post(&mut conn, &part(vec![key(), other()], vec![]), at(1.)).unwrap();
    let listed = stored(&conn, &pin, Os::Linux).unwrap().unwrap();
    assert_eq!(listed.required, vec![key(), other()]);
    assert!(listed.passed.is_empty() && !listed.listing_complete);
    post(&mut conn, &part(vec![], vec![key()]), at(2.)).unwrap();
    post(&mut conn, &part(vec![], vec![]), at(3.)).unwrap();
    let alive = progress(&conn, at(4.)).unwrap();
    assert_eq!(alive.verdicts_at, Some(at(2.)));
    assert_eq!(alive.posted_at, Some(at(3.)));
    assert_eq!(alive.passed, 1);

    // A pass that is not an obligation, or a part under another policy, is refused.
    let stray = ResultKey {
        check: CheckName::new("unit:stray").unwrap(),
        ..key()
    };
    assert!(post(&mut conn, &part(vec![], vec![stray]), at(5.)).is_err());
    let old = Part {
        policy_hash: InputHash::new("d".repeat(64)).unwrap(),
        ..part(vec![], vec![])
    };
    assert!(post(&mut conn, &old, at(5.)).is_err());
    assert_eq!(progress(&conn, at(5.)).unwrap().posted_at, Some(at(3.)));

    // The round's final evidence contains every posted key, so the hub accepts it.
    let last = Evidence {
        pin: pin.clone(),
        platform: Os::Linux,
        policy_hash: policy(),
        listing_complete: true,
        required: vec![key(), other()],
        passed: vec![key(), other()],
        failed: vec![],
        dropped_witnesses: vec![],
        deferred: vec![],
        incomplete: vec![],
    };
    write(&mut conn, |tx| save_evidence(tx, &lease, &last, at(6.))).unwrap();
    let done = progress(&conn, at(7.)).unwrap();
    assert_eq!(done.verdicts_at, Some(at(6.)));
    assert_eq!(done.passed, 2);
}
