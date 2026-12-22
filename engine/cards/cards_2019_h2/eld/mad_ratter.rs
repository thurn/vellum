// Generated from the card store by `just card header`: notes go below the end marker.
//! Mad Ratter {3}{R}
//! Creature — Goblin, 1/2
//!
//! Whenever you draw your second card each turn, create two 1/1 black Rat creature tokens.
// End of the generated card header.
// Phase draft c16954ddba25: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Mad Ratter
static RAT: CardDef = Token::RatToken.card();

pub static CARD: CardDef =
    Printed::MadRatter
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&create_tokens(you(), &RAT, 2)),
        ])
        .card()
        .creating(&[&RAT]);
