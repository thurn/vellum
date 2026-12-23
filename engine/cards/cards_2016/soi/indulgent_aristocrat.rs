// Generated from the card store by `just card header`: notes go below the end marker.
//! Indulgent Aristocrat {B}
//! Creature — Vampire Noble, 1/1
//!
//! Lifelink
//! {2}, Sacrifice a creature: Put a +1/+1 counter on each Vampire you control.
// End of the generated card header.
// Phase draft a1ed509c789d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IndulgentAristocrat
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Subtype(Subtype::Vampire),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
