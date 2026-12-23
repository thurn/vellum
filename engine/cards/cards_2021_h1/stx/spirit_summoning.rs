// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit Summoning {1}{R/W}{R/W}
//! Sorcery — Lesson
//!
//! Create a 3/2 red and white Spirit creature token.
// End of the generated card header.
// Phase draft 60bc5c5ce837: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Spirit Summoning
static SPIRIT: CardDef = Token::SpiritTokenWr.card();

pub static CARD: CardDef = Printed::SpiritSummoning
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SPIRIT, 1))])
    .card()
    .creating(&[&SPIRIT]);
