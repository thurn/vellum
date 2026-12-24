// Generated from the card store by `just card header`: notes go below the end marker.
//! Destructive Digger {2}{R}
//! Creature — Goblin, 3/2
//!
//! {3}, {T}, Sacrifice an artifact or land: Draw a card.
// End of the generated card header.
// Provisional (unread a85f7ccb3a92, rulings, ui): `just set debt` says what is left to settle.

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
