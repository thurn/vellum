//! The checks upkeep switched off for a train reach its verifiers, which leave them out of the
//! train's listing even after a landing on `staging` switches them back on.

use super::*;
use crate::hub::open_in_memory;
use crate::hub::train::switch_offs::{self, SwitchOff};
use ignite_core::ids::CheckName;

fn switch_off(tx: &Transaction<'_>, pin: &Pin, check: &str) {
    switch_offs::record(
        tx,
        &SwitchOff {
            check: check.parse().unwrap(),
            result: ResultKey {
                check: check.parse().unwrap(),
                hash: "ab".repeat(32).parse().unwrap(),
                platform: None,
            },
            pin: pin.clone(),
            ticket: "AY46X".parse().unwrap(),
            reason: "The repair window ended.".into(),
            at: NOW,
        },
    )
    .unwrap();
}

#[test]
fn a_verify_claim_names_each_check_switched_off_for_the_train_once() {
    let mut conn = open_in_memory().unwrap();
    let pin = start(&mut conn);
    let tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .unwrap();
    // Upkeep switched `unit:one` off twice, because a staging landing switched it on between.
    for check in ["unit:one", "unit:two", "unit:one"] {
        switch_off(&tx, &pin, check);
    }
    tx.commit().unwrap();

    let reply = send(
        &mut conn,
        &linux(),
        Action::Claim {
            pin: pin.clone(),
            operation: Operation::Verify(Os::Linux),
        },
        NOW,
    )
    .unwrap();

    let names: Vec<_> = reply.switched_off.iter().map(CheckName::as_str).collect();
    assert_eq!(names, ["unit:one", "unit:two"]);
}
