// Generated from the card store by `just card header`: notes go below the end marker.
//! Ferocious Pup {2}{G}
//! Creature — Wolf, 0/1
//!
//! When this creature enters, create a 2/2 green Wolf creature token.
// End of the generated card header.
// Provisional (unread bb92fc00f428, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ferocious Pup
static WOLF: CardDef = Token::WolfTokenG.card();

pub static CARD: CardDef = Printed::FerociousPup
    .abilities(&[when_enters(&create_tokens(you(), &WOLF, 1))])
    .card()
    .creating(&[&WOLF]);
