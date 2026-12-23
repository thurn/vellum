// Generated from the card store by `just card header`: notes go below the end marker.
//! Destructive Digger {2}{R}
//! Creature — Goblin, 3/2
//!
//! {3}, {T}, Sacrifice an artifact or land: Draw a card.
// End of the generated card header.
// Phase draft a85f7ccb3a92: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DestructiveDigger
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::LAND),
            ])),
        ],
    ))
    .effect(&draw(you(), 1))])
    .card();
