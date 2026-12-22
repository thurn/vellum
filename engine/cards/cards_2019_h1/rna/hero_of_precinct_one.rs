// Generated from the card store by `just card header`: notes go below the end marker.
//! Hero of Precinct One {1}{W}
//! Creature — Human Warrior, 2/2
//!
//! Whenever you cast a multicolored spell, create a 1/1 white Human creature token.
// End of the generated card header.
// Phase draft e2d6a982e71f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Hero of Precinct One
static HUMAN: CardDef = Token::HumanToken.card();

pub static CARD: CardDef = Printed::HeroOfPrecinctOne
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored))
            .effect(&create_tokens(you(), &HUMAN, 1)),
    ])
    .card()
    .creating(&[&HUMAN]);
