// Generated from the card store by `just card header`: notes go below the end marker.
//! Elemental Summoning {3}{U/R}{U/R}
//! Sorcery — Lesson
//!
//! Create a 4/4 blue and red Elemental creature token.
// End of the generated card header.
// Phase draft 8f293086e144: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Elemental Summoning
static ELEMENTAL: CardDef = Token::ElementalToken.card();

pub static CARD: CardDef = Printed::ElementalSummoning
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &ELEMENTAL, 1))])
    .card()
    .creating(&[&ELEMENTAL]);
