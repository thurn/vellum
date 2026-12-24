// Generated from the card store by `just card header`: notes go below the end marker.
//! Akki Scrapchomper {R}
//! Creature — Phyrexian Goblin, 1/1
//!
//! {1}{R}, {T}, Sacrifice an artifact or land: Draw a card.
// End of the generated card header.
// Provisional (unread 6dd7c0cd8c02, rulings, ui): `just set debt` says what is left to settle.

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
