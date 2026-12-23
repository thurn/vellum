// Generated from the card store by `just card header`: notes go below the end marker.
//! Novice Dissector {3}{B}
//! Creature — Troll Warlock, 3/3
//!
//! {1}, Sacrifice another creature: Put a +1/+1 counter on target creature. Activate only as a
//! sorcery.
// End of the generated card header.
// Phase draft c3e99ad7fae9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoviceDissector
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
    ))
    .as_a_sorcery()
    .target(&TargetSpec::creature())
    .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
