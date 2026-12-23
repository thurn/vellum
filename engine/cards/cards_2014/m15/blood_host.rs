// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Host {3}{B}{B}
//! Creature — Vampire, 3/3
//!
//! {1}{B}, Sacrifice another creature: Put a +1/+1 counter on this creature and you gain 2 life.
// End of the generated card header.
// Phase draft 66518f5c09ee: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodHost
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
    ))
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        gain_life(you(), 2),
    ]))])
    .card();
