// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion Reinforcements {1}{W}
//! Creature — Human Warrior Ally, 1/1
//!
//! Flash
//! When this creature enters, create a 1/1 white Ally creature token.
// End of the generated card header.
// Provisional (unread f7cc2101bd07, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Invasion Reinforcements
static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::InvasionReinforcements
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&create_tokens(you(), &ALLY, 1))])
    .card()
    .creating(&[&ALLY]);
