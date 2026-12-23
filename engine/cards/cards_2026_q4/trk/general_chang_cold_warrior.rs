// Generated from the card store by `just card header`: notes go below the end marker.
//! General Chang, Cold Warrior {B}
//! Legendary Creature — Klingon Warrior Officer, 1/2
//!
//! {1}, Sacrifice a creature: Put a +1/+1 counter on each Klingon you control.
// End of the generated card header.
// Phase draft a1b963564241: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeneralChangColdWarrior
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Subtype(Subtype::Klingon),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
