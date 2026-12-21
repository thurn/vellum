// Generated from the card store by `just card header`: notes go below the end marker.
//! Scour All Possibilities {1}{U}
//! Sorcery
//!
//! Scry 2, then draw a card.
//! Flashback {4}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft e5b3f44463a8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScourAllPossibilities
    .abilities(&[Ability::spell().effect(&sequence(&[scry(you(), 2), draw(you(), 1)]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{U}"),
        parts: &[],
    }])
    .card();
