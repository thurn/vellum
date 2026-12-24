// Generated from the card store by `just card header`: notes go below the end marker.
//! Jedit's Dragoons {5}{W}
//! Creature — Cat Soldier, 2/5
//!
//! Vigilance
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Provisional (unread 00c165951571, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeditsDragoons
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();
