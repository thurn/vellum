// Generated from the card store by `just card header`: notes go below the end marker.
//! Hordeling Outburst {1}{R}{R}
//! Sorcery
//!
//! Create three 1/1 red Goblin creature tokens.
// End of the generated card header.
// Phase draft bf9c12c53efc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Hordeling Outburst
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::HordelingOutburst
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &GOBLIN, 3))])
    .card()
    .creating(&[&GOBLIN]);
