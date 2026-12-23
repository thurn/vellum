// Generated from the card store by `just card header`: notes go below the end marker.
//! Scarland Thrinax {B}{R}{G}
//! Creature — Lizard, 2/2
//!
//! Sacrifice a creature: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft bc738ef7ddf0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScarlandThrinax
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
