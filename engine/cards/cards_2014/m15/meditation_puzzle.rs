// Generated from the card store by `just card header`: notes go below the end marker.
//! Meditation Puzzle {3}{W}{W}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! You gain 8 life.
// End of the generated card header.
// Phase draft 465eba5bcbad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeditationPuzzle
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell().effect(&gain_life(you(), 8))])
    .card();
