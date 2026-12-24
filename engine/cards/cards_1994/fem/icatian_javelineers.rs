// Generated from the card store by `just card header`: notes go below the end marker.
//! Icatian Javelineers {W}
//! Creature — Human Soldier, 1/1
//!
//! This creature enters with a javelin counter on it.
//! {T}, Remove a javelin counter from this creature: It deals 1 damage to any target.
// End of the generated card header.
// Phase draft 7dc188660bb3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcatianJavelineers
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Javelin,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove(CounterKind::Javelin),
        ]))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
