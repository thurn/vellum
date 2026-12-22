// Generated from the card store by `just card header`: notes go below the end marker.
//! Faithless Looting {R}
//! Sorcery
//!
//! Draw two cards, then discard two cards.
//! Flashback {2}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft 3e39a0966d97: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaithlessLooting
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 2), discard(you(), 2)]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{R}"),
        parts: &[],
    }])
    .card();
