// Generated from the card store by `just card header`: notes go below the end marker.
//! Sultai Banner {3}
//! Artifact
//!
//! {T}: Add {B}, {G}, or {U}.
//! {B}{G}{U}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Phase draft a79cbb5b4e9a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SultaiBanner
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0110,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{B}{G}{U}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
