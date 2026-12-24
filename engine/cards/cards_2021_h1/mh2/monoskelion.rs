// Generated from the card store by `just card header`: notes go below the end marker.
//! Monoskelion {2}
//! Artifact Creature — Construct, 1/1
//!
//! This creature enters with a +1/+1 counter on it.
//! {1}, Remove a +1/+1 counter from this creature: It deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 77f7793c423b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Monoskelion
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
