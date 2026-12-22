// Generated from the card store by `just card header`: notes go below the end marker.
//! Radical Idea {1}{U}
//! Instant
//!
//! Draw a card.
//! Jump-start (You may cast this card from your graveyard by discarding a card in addition to
//! paying its other costs. Then exile this card.)
// End of the generated card header.
// Phase draft 6ced36c2fe8c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadicalIdea
    .abilities(&[Ability::spell().effect(&draw(you(), 1))])
    .casting(&[CastingOption::keyed(CostKeyword::JumpStart, ManaCost::NONE)])
    .card();
