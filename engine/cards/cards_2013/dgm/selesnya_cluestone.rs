// Generated from the card store by `just card header`: notes go below the end marker.
//! Selesnya Cluestone {3}
//! Artifact
//!
//! {T}: Add {G} or {W}.
//! {G}{W}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread f970782ee91f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelesnyaCluestone
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0001,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{G}{W}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
