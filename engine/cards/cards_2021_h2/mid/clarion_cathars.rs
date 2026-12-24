// Generated from the card store by `just card header`: notes go below the end marker.
//! Clarion Cathars {3}{W}
//! Creature — Human Knight, 3/3
//!
//! When this creature enters, create a 1/1 white Human creature token.
// End of the generated card header.
// Provisional (unread 7626e234e2ba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Clarion Cathars
static HUMAN: CardDef = Token::HumanTokenW.card();

pub static CARD: CardDef = Printed::ClarionCathars
    .abilities(&[when_enters(&create_tokens(you(), &HUMAN, 1))])
    .card()
    .creating(&[&HUMAN]);
