// Generated from the card store by `just card header`: notes go below the end marker.
//! Adaptive Gemguard {3}{W}
//! Artifact Creature — Gnome, 3/3
//!
//! Tap two untapped artifacts and/or creatures you control: Put a +1/+1 counter on this creature.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdaptiveGemguard
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::tap_n(
        Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
        2,
    )]))
    .as_a_sorcery()
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
