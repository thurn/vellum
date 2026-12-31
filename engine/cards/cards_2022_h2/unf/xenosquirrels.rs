// Generated from the card store by `just card header`: notes go below the end marker.
//! Xenosquirrels {1}{B}
//! Creature — Alien Squirrel, 0/0
//!
//! This creature enters with two +1/+1 counters on it.
//! After you roll a die, you may remove a +1/+1 counter from this creature. If you do, increase or
//! decrease the result by 1.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Xenosquirrels
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::replacing(&Replacement::adjusts_die(
            DieAdjustmentPayment::RemoveCounter(CounterKind::PlusOne),
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
