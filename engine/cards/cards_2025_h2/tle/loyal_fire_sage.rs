// Generated from the card store by `just card header`: notes go below the end marker.
//! Loyal Fire Sage {2}{R}
//! Creature — Human Cleric Ally, 3/3
//!
//! Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)
//! {5}: Create a 1/1 white Ally creature token.
// End of the generated card header.
// Phase draft b1c22ef2785a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Loyal Fire Sage
static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::LoyalFireSage
    .abilities(&[
        firebending(1),
        Ability::activated(Cost::mana(mana("{5}"))).effect(&create_tokens(you(), &ALLY, 1)),
    ])
    .card()
    .creating(&[&ALLY]);
