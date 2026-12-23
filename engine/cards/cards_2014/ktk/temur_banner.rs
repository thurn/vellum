// Generated from the card store by `just card header`: notes go below the end marker.
//! Temur Banner {3}
//! Artifact
//!
//! {T}: Add {G}, {U}, or {R}.
//! {G}{U}{R}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Phase draft 7cbf4024fe9e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
