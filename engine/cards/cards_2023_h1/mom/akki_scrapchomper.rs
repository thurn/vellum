// Generated from the card store by `just card header`: notes go below the end marker.
//! Akki Scrapchomper {R}
//! Creature — Phyrexian Goblin, 1/1
//!
//! {1}{R}, {T}, Sacrifice an artifact or land: Draw a card.
// End of the generated card header.
// Phase draft 6dd7c0cd8c02: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkkiScrapchomper
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{R}"),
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
