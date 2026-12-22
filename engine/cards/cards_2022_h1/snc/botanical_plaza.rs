// Generated from the card store by `just card header`: notes go below the end marker.
//! Botanical Plaza
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G} or {W}.
//! {2}{G}{W}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Phase draft 7b1b55764afe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BotanicalPlaza
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0001,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{2}{G}{W}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
