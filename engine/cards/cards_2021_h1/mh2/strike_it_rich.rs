// Generated from the card store by `just card header`: notes go below the end marker.
//! Strike It Rich {R}
//! Sorcery
//!
//! Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any
//! color.")
//! Flashback {2}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft e6a9b30b2100: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::StrikeItRich
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &TREASURE, 1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{R}"),
        parts: &[],
    }])
    .card()
    .creating(&[&TREASURE]);
