// Generated from the card store by `just card header`: notes go below the end marker.
//! Hieroglyphic Illumination {3}{U}
//! Instant
//!
//! Draw two cards.
//! Cycling {U} ({U}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread ff2c918fa1fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HieroglyphicIllumination
    .abilities(&[
        Ability::spell().effect(&draw(you(), 2)),
        Ability::cycling(mana("{U}")),
    ])
    .card();
