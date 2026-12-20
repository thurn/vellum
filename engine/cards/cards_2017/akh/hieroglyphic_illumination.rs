// Generated from the card store by `just card header`: notes go below the end marker.
//! Hieroglyphic Illumination {3}{U}
//! Instant
//!
//! Draw two cards.
//! Cycling {U} ({U}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft ff2c918fa1fe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HieroglyphicIllumination
    .abilities(&[
        Ability::spell().effect(&draw(you(), 2)),
        Ability::cycling(mana("{U}")),
    ])
    .card();
