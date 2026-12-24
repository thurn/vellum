// Generated from the card store by `just card header`: notes go below the end marker.
//! Soothsayer Adept {1}{U}
//! Creature — Merfolk Wizard, 1/3
//!
//! {1}{U}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 1b9c30518cc2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoothsayerAdept
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
