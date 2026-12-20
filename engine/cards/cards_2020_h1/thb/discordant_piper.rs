// Generated from the card store by `just card header`: notes go below the end marker.
//! Discordant Piper {1}{B}
//! Creature — Zombie Satyr, 2/1
//!
//! When this creature dies, create a 0/1 white Goat creature token.
// End of the generated card header.
// Phase draft d2986617b509: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Discordant Piper
static GOAT: CardDef = Token::GoatToken.card();

pub static CARD: CardDef = Printed::DiscordantPiper
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &GOAT, 1))])
    .card()
    .creating(&[&GOAT]);
