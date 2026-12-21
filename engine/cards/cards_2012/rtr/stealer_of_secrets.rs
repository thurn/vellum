// Generated from the card store by `just card header`: notes go below the end marker.
//! Stealer of Secrets {2}{U}
//! Creature — Human Rogue, 2/2
//!
//! Whenever this creature deals combat damage to a player, draw a card.
// End of the generated card header.
// Phase draft b37ead5589a7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StealerOfSecrets
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();
