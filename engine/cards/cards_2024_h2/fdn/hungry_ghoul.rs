// Generated from the card store by `just card header`: notes go below the end marker.
//! Hungry Ghoul {1}{B}
//! Creature — Zombie, 2/2
//!
//! {1}, Sacrifice another creature: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 73486355d2da: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HungryGhoul
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
