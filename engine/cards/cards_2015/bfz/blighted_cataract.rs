// Generated from the card store by `just card header`: notes go below the end marker.
//! Blighted Cataract
//! Land
//!
//! {T}: Add {C}.
//! {5}{U}, {T}, Sacrifice this land: Draw two cards.
// End of the generated card header.
// Provisional (unread bc4e503bf2da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightedCataract
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{5}{U}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 2)),
    ])
    .card();
