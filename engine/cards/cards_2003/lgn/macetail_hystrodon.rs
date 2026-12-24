// Generated from the card store by `just card header`: notes go below the end marker.
//! Macetail Hystrodon {6}{R}
//! Creature — Beast, 4/4
//!
//! First strike, haste
//! Cycling {3} ({3}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread bc1ebe4f861d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MacetailHystrodon
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
    .abilities(&[Ability::cycling(mana("{3}"))])
    .card();
