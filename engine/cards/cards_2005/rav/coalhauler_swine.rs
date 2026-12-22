// Generated from the card store by `just card header`: notes go below the end marker.
//! Coalhauler Swine {4}{R}{R}
//! Creature — Boar Beast, 4/4
//!
//! Whenever this creature is dealt damage, it deals that much damage to each player.
// End of the generated card header.
// Phase draft 0358af710f61: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoalhaulerSwine
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::DealDamage {
            to: Recipients::Players(each_player()),
            amount: Amount::Carried,
        }),
    ])
    .card();
