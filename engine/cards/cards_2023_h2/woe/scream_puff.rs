// Generated from the card store by `just card header`: notes go below the end marker.
//! Scream Puff {4}{B}
//! Creature — Horror, 4/5
//!
//! Deathtouch
//! Whenever this creature deals combat damage to a player, create a Food token. (It's an artifact
//! with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Phase draft d07d40e11cb8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::ScreamPuff
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens(
            you(),
            &FOOD,
            1,
        )),
    ])
    .card()
    .creating(&[&FOOD]);
