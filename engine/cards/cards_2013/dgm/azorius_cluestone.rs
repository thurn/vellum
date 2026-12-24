// Generated from the card store by `just card header`: notes go below the end marker.
//! Azorius Cluestone {3}
//! Artifact
//!
//! {T}: Add {W} or {U}.
//! {W}{U}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread 79064bbde9e0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AzoriusCluestone
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0011,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{W}{U}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
