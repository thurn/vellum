// Generated from the card store by `just card header`: notes go below the end marker.
//! Razorkin Hordecaller {4}{R}
//! Creature — Human Clown Berserker, 4/4
//!
//! Haste
//! Whenever you attack, create a 1/1 red Gremlin creature token.
// End of the generated card header.
// Phase draft 9d2887468b03: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Razorkin Hordecaller
static GREMLIN: CardDef = Token::GremlinToken.card();

pub static CARD: CardDef = Printed::RazorkinHordecaller
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You)).effect(&create_tokens(
            you(),
            &GREMLIN,
            1,
        )),
    ])
    .card()
    .creating(&[&GREMLIN]);
