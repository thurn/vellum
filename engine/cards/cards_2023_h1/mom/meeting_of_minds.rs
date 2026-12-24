// Generated from the card store by `just card header`: notes go below the end marker.
//! Meeting of Minds {3}{U}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Draw two cards.
// End of the generated card header.
// Provisional (unread 390adccd61dd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeetingOfMinds
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .card();
