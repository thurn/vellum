// Generated from the card store by `just card header`: notes go below the end marker.
//! Think Twice {1}{U}
//! Instant
//!
//! Draw a card.
//! Flashback {2}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft fb903d9b7384: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThinkTwice
    .abilities(&[Ability::spell().effect(&draw(you(), 1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{U}"),
        parts: &[],
    }])
    .card();
