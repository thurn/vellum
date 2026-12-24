// Generated from the card store by `just card header`: notes go below the end marker.
//! Etherium Astrolabe {2}{U}
//! Artifact
//!
//! Flash
//! {B}, {T}, Sacrifice an artifact: Draw a card.
// End of the generated card header.
// Provisional (unread a47f6ab4b53f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtheriumAstrolabe
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
        ],
    ))
    .effect(&draw(you(), 1))])
    .card();
