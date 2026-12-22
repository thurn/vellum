// Generated from the card store by `just card header`: notes go below the end marker.
//! Stern Lesson {2}{U}
//! Instant
//!
//! Draw two cards, then discard a card. Create a tapped Powerstone token. (It's an artifact with
//! "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// End of the generated card header.
// Phase draft e0422457080e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::SternLesson
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        discard(you(), 1),
        create_tapped_tokens(you(), &POWERSTONE, 1),
    ]))])
    .card()
    .creating(&[&POWERSTONE]);
