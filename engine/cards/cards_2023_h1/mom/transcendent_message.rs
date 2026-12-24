// Generated from the card store by `just card header`: notes go below the end marker.
//! Transcendent Message {X}{U}{U}{U}{U}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Draw X cards.
// End of the generated card header.
// Provisional (unread c95b0662260d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TranscendentMessage
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::X,
    })])
    .card();
