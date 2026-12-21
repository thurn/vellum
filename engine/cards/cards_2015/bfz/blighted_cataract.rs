// Generated from the card store by `just card header`: notes go below the end marker.
//! Blighted Cataract
//! Land
//!
//! {T}: Add {C}.
//! {5}{U}, {T}, Sacrifice this land: Draw two cards.
// End of the generated card header.
// Phase draft bc4e503bf2da: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
