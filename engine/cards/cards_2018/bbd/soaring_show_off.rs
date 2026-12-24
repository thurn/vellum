// Generated from the card store by `just card header`: notes go below the end marker.
//! Soaring Show-Off {2}{U}
//! Creature — Bird Warrior, 2/2
//!
//! Flying
//! When this creature enters, each player draws a card.
// End of the generated card header.
// Provisional (unread 69db64c08796, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoaringShowOff
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&draw(each_player(), 1))])
    .card();
