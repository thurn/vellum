// Generated from the card store by `just card header`: notes go below the end marker.
//! Whitesun's Passage {1}{W}
//! Instant
//!
//! You gain 5 life.
// End of the generated card header.
// Provisional (unread 46dd80bf6390, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhitesunsPassage
    .abilities(&[Ability::spell().effect(&gain_life(you(), 5))])
    .card();
