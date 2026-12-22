// Generated from the card store by `just card header`: notes go below the end marker.
//! Transcendent Message {X}{U}{U}{U}{U}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Draw X cards.
// End of the generated card header.
// Phase draft c95b0662260d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TranscendentMessage
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::X,
    })])
    .card();
