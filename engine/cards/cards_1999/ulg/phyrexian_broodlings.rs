// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Broodlings {1}{B}{B}
//! Creature — Phyrexian Minion, 2/2
//!
//! {1}, Sacrifice a creature: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft c55c09ff738c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianBroodlings
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
