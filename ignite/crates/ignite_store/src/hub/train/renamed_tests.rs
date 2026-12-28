//! A replacement for an excluded landing can rename or delete the check that failed, so no round
//! can ever pass that check under its original name.

use super::*;
use crate::hub::retirements::{self, Retirement};

fn retire(tx: &Transaction<'_>, commit: &str, state: &str) {
    tx.execute("DELETE FROM check_retirements", []).unwrap();
    tx.execute(
        "INSERT OR REPLACE INTO regressions(check_name,ticket,first_bad,last_good,state)
         VALUES ('unit:second','T1','cccc','aaaa',?1)",
        [state],
    )
    .unwrap();
    retirements::record(
        tx,
        &Retirement {
            check: "unit:second",
            ticket: "T1",
            commit,
            actor: "agent",
            machine: "m-1",
            note: "renamed",
            evidence: retirements::CANDIDATE_LISTING,
            at: NOW,
        },
    )
    .unwrap();
}

/// On December 28 release train 57 passed all 1,103 checks it required, and the hub refused the
/// evidence every round, because the replacement for a landing that train 56 excluded had
/// renamed the failing test.
#[test]
fn a_check_that_the_replacement_retired_needs_no_pass() {
    let mut conn = hub::open_in_memory().unwrap();
    let (pin, lease) = conflicted_second_train(&mut conn);
    let mut tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    nomination::conflicted(&mut tx, &lease, &sha("cccc"), "src/a conflicts", NOW).unwrap();
    tx.commit().unwrap();
    let m = "m-1".parse().unwrap();
    write(&mut conn, |tx| {
        let nominate = Remedy::Nominate {
            source: sha("cccc"),
            receipt: sha("eeee"),
            owner: "T3".parse().unwrap(),
        };
        remedies::apply(tx, &pin, nominate, &m, "eeee fixed it", NOW).map(|_| ())
    })
    .unwrap();
    let record = status(&conn).unwrap().active.unwrap();
    let evidence = |required: Vec<ResultKey>| Evidence {
        pin: pin.clone(),
        platform: Os::Linux,
        policy_hash: InputHash::new("c".repeat(64)).unwrap(),
        listing_complete: true,
        required,
        passed: vec![key()],
        failed: vec![],
        dropped_witnesses: vec![],
        deferred: vec![],
        incomplete: vec![],
        failed_listings: vec![],
        listing_failures: std::collections::BTreeMap::new(),
    };
    write(&mut conn, |tx| {
        let refused = |all: Evidence| {
            let error = restoration::verified(tx, &record, &[all]).unwrap_err();
            assert!(error.to_string().contains("unit:second"), "{error}");
        };
        let absent = evidence(vec![key()]);
        // Nothing retired the check, another landing did, or its regression reopened since.
        refused(absent.clone());
        retire(tx, "ffff", "retired");
        refused(absent.clone());
        retire(tx, "eeee", "open");
        refused(absent.clone());

        // A verifier that still lists the check, or cannot tell, has not seen it deleted.
        retire(tx, "eeee", "retired");
        refused(evidence(vec![key(), second_check()]));
        let mut deferred = absent.clone();
        deferred.deferred = vec![second_check()];
        refused(deferred);
        let mut partial = absent.clone();
        partial.listing_complete = false;
        refused(partial);

        restoration::verified(tx, &record, &[absent])
    })
    .unwrap();
    assert_eq!(
        dispositions(&conn, pin.train).unwrap()[0].verified_replacement,
        Some(sha("eeee"))
    );
    assert!(exclusions(&conn).unwrap().is_empty());
}
