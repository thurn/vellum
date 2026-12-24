// Generated from the card store by `just card header`: notes go below the end marker.
//! Meditation Puzzle {3}{W}{W}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! You gain 8 life.
// End of the generated card header.
// Provisional (unread 465eba5bcbad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeditationPuzzle
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell().effect(&gain_life(you(), 8))])
    .card();
