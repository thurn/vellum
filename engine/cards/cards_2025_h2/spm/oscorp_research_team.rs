// Generated from the card store by `just card header`: notes go below the end marker.
//! Oscorp Research Team {3}{U}
//! Creature — Human Scientist, 1/5
//!
//! {6}{U}: Draw two cards.
// End of the generated card header.
// Phase draft 6322a1c6f7f6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OscorpResearchTeam
    .abilities(&[Ability::activated(Cost::mana(mana("{6}{U}"))).effect(&draw(you(), 2))])
    .card();
