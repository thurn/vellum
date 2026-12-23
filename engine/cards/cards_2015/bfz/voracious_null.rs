// Generated from the card store by `just card header`: notes go below the end marker.
//! Voracious Null {2}{B}
//! Creature — Zombie, 2/2
//!
//! {1}{B}, Sacrifice another creature: Put two +1/+1 counters on this creature. Activate only as a
//! sorcery.
// End of the generated card header.
// Phase draft 60e8c72f94d3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoraciousNull
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
    ))
    .as_a_sorcery()
    .effect(&add_counters(this(), CounterKind::PlusOne, 2))])
    .card();
