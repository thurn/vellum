// Generated from the card store by `just card header`: notes go below the end marker.
//! Thraxodemon {1}{B}
//! Creature — Demon, 2/2
//!
//! {3}, {T}, Sacrifice another creature or artifact: Draw a card.
// End of the generated card header.
// Phase draft 34ada2ba8ee7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thraxodemon
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
            ])),
        ],
    ))
    .effect(&draw(you(), 1))])
    .card();
