// Generated from the card store by `just card header`: notes go below the end marker.
//! Botanical Plaza
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G} or {W}.
//! {2}{G}{W}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Provisional (unread 7b1b55764afe, rulings, ui): `just set debt` says what is left to settle.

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
