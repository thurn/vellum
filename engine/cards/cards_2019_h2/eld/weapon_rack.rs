// Generated from the card store by `just card header`: notes go below the end marker.
//! Weapon Rack {4}
//! Artifact
//!
//! This artifact enters with three +1/+1 counters on it.
//! {T}: Move a +1/+1 counter from this artifact onto target creature. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 93d8985f6c02, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeaponRack
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::TAP)
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&move_counter(CounterKind::PlusOne, this(), target())),
    ])
    .card();
