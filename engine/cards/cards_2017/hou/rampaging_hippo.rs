// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampaging Hippo {4}{G}{G}
//! Creature — Hippo, 5/6
//!
//! Trample
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 23b226af2009, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RampagingHippo
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
