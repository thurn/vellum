// Generated from the card store by `just card header`: notes go below the end marker.
//! Thragtusk {4}{G}
//! Creature — Beast, 5/3
//!
//! When this creature enters, you gain 5 life.
//! When this creature leaves the battlefield, create a 3/3 green Beast creature token.
// End of the generated card header.
// Phase draft 1df691eb421c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Thragtusk
static BEAST: CardDef = Token::BeastToken.card();

pub static CARD: CardDef = Printed::Thragtusk
    .abilities(&[
        when_enters(&gain_life(you(), 5)),
        Ability::triggered(&Trigger::LEAVES).effect(&create_tokens(you(), &BEAST, 1)),
    ])
    .card()
    .creating(&[&BEAST]);
