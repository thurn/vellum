// Generated from the card store by `just card header`: notes go below the end marker.
//! Scream Puff {4}{B}
//! Creature — Horror, 4/5
//!
//! Deathtouch
//! Whenever this creature deals combat damage to a player, create a Food token. (It's an artifact
//! with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (unread d07d40e11cb8, rulings, ui): `just set debt` says what is left to settle.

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
