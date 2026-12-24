// Generated from the card store by `just card header`: notes go below the end marker.
//! Head of the Homestead {3}{G/W}{G/W}
//! Creature — Rabbit Citizen, 3/2
//!
//! When this creature enters, create two 1/1 white Rabbit creature tokens.
// End of the generated card header.
// Provisional (unread 6a8e9eeb9f14, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Head of the Homestead
static RABBIT: CardDef = Token::RabbitToken.card();

pub static CARD: CardDef = Printed::HeadOfTheHomestead
    .abilities(&[when_enters(&create_tokens(you(), &RABBIT, 2))])
    .card()
    .creating(&[&RABBIT]);
