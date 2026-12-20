// Generated from the card store by `just card header`: notes go below the end marker.
//! Ral's Reinforcements {1}{R}
//! Sorcery
//!
//! Create two 1/1 blue and red Elemental creature tokens.
// End of the generated card header.
// Phase draft 5495398fa648: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Ral's Reinforcements
static ELEMENTAL: CardDef = Token::ElementalTokenUr.card();

pub static CARD: CardDef = Printed::RalsReinforcements
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &ELEMENTAL, 2))])
    .card()
    .creating(&[&ELEMENTAL]);
