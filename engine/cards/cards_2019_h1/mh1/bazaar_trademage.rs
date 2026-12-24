// Generated from the card store by `just card header`: notes go below the end marker.
//! Bazaar Trademage {2}{U}
//! Creature — Human Wizard, 3/4
//!
//! Flying
//! When this creature enters, draw two cards, then discard three cards.
// End of the generated card header.
// Provisional (unread ecac11e35afc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BazaarTrademage
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[draw(you(), 2), discard(you(), 3)]))])
    .card();
