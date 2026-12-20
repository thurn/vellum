// Generated from the card store by `just card header`: notes go below the end marker.
//! Soothsayer Adept {1}{U}
//! Creature — Merfolk Wizard, 1/3
//!
//! {1}{U}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Phase draft 1b9c30518cc2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoothsayerAdept
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
