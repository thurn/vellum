// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Fodder {1}{R}
//! Sorcery
//!
//! Create two 1/1 red Goblin creature tokens.
// End of the generated card header.
// Provisional (unread 581a61620f79, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dragon Fodder
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::DragonFodder
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &GOBLIN, 2))])
    .card()
    .creating(&[&GOBLIN]);
