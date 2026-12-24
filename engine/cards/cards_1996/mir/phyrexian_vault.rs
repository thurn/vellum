// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Vault {3}
//! Artifact
//!
//! {2}, {T}, Sacrifice a creature: Draw a card.
// End of the generated card header.
// Provisional (unread cf74de475ef1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianVault
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ],
    ))
    .effect(&draw(you(), 1))])
    .card();
