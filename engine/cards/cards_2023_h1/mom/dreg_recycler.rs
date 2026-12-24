// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreg Recycler {1}{B}
//! Creature — Phyrexian Beast, 2/2
//!
//! {T}, Sacrifice an artifact or creature: Each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Phase draft 073f6444bddc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DregRecycler
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ])),
    ]))
    .effect(&sequence(&[
        lose_life(each_opponent(), 1),
        gain_life(you(), 1),
    ]))])
    .card();
