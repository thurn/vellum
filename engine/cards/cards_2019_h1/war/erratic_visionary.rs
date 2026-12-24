// Generated from the card store by `just card header`: notes go below the end marker.
//! Erratic Visionary {1}{U}
//! Creature — Human Wizard, 1/3
//!
//! {1}{U}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 91ffe4c6a2d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErraticVisionary
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
