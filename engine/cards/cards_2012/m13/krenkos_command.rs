// Generated from the card store by `just card header`: notes go below the end marker.
//! Krenko's Command {1}{R}
//! Sorcery
//!
//! Create two 1/1 red Goblin creature tokens.
// End of the generated card header.
// Provisional (unread 57410b74570d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Krenko's Command
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::KrenkosCommand
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &GOBLIN, 2))])
    .card()
    .creating(&[&GOBLIN]);
