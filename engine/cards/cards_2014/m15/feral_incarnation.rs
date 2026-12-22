// Generated from the card store by `just card header`: notes go below the end marker.
//! Feral Incarnation {8}{G}
//! Sorcery
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Create three 3/3 green Beast creature tokens.
// End of the generated card header.
// Phase draft b401033f7bc9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Feral Incarnation
static BEAST: CardDef = Token::BeastTokenG.card();

pub static CARD: CardDef = Printed::FeralIncarnation
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &BEAST, 3))])
    .card()
    .creating(&[&BEAST]);
