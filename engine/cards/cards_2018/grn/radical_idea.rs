// Generated from the card store by `just card header`: notes go below the end marker.
//! Radical Idea {1}{U}
//! Instant
//!
//! Draw a card.
//! Jump-start (You may cast this card from your graveyard by discarding a card in addition to
//! paying its other costs. Then exile this card.)
// End of the generated card header.
// Provisional (unread 6ced36c2fe8c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadicalIdea
    .abilities(&[Ability::spell().effect(&draw(you(), 1))])
    .casting(&[CastingOption::keyed(CostKeyword::JumpStart, ManaCost::NONE)])
    .card();
