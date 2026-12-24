// Generated from the card store by `just card header`: notes go below the end marker.
//! Kyoshi Warriors {3}{W}
//! Creature — Human Warrior Ally, 3/3
//!
//! When this creature enters, create a 1/1 white Ally creature token.
// End of the generated card header.
// Provisional (unread ef985da90558, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kyoshi Warriors
static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::KyoshiWarriors
    .abilities(&[when_enters(&create_tokens(you(), &ALLY, 1))])
    .card()
    .creating(&[&ALLY]);
