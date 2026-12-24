// Generated from the card store by `just card header`: notes go below the end marker.
//! Turntimber Ascetic {4}{G}
//! Creature — Giant Cleric, 5/4
//!
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Provisional (unread edacea589716, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurntimberAscetic
    .abilities(&[when_enters(&gain_life(you(), 3))])
    .card();
