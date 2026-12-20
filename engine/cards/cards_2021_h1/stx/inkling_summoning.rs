// Generated from the card store by `just card header`: notes go below the end marker.
//! Inkling Summoning {1}{W/B}{W/B}
//! Sorcery — Lesson
//!
//! Create a 2/1 white and black Inkling creature token with flying.
// End of the generated card header.
// Phase draft 71a8a11079e5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Inkling Summoning
static INKLING: CardDef = Token::InklingToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::InklingSummoning
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &INKLING, 1))])
    .card()
    .creating(&[&INKLING]);
