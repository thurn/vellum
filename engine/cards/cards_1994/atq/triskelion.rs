// Generated from the card store by `just card header`: notes go below the end marker.
//! Triskelion {6}
//! Artifact Creature — Construct, 1/1
//!
//! This creature enters with three +1/+1 counters on it.
//! Remove a +1/+1 counter from this creature: It deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread db3de74ffb0e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Triskelion
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::PlusOne)]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
