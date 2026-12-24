// Generated from the card store by `just card header`: notes go below the end marker.
//! Discordant Piper {1}{B}
//! Creature — Zombie Satyr, 2/1
//!
//! When this creature dies, create a 0/1 white Goat creature token.
// End of the generated card header.
// Provisional (unread d2986617b509, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Discordant Piper
static GOAT: CardDef = Token::GoatToken.card();

pub static CARD: CardDef = Printed::DiscordantPiper
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &GOAT, 1))])
    .card()
    .creating(&[&GOAT]);
