// Generated from the card store by `just card header`: notes go below the end marker.
//! Temur Banner {3}
//! Artifact
//!
//! {T}: Add {G}, {U}, or {R}.
//! {G}{U}{R}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread 7cbf4024fe9e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemurBanner
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1010,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{G}{U}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
