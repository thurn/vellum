// Generated from the card store by `just card header`: notes go below the end marker.
//! Coalhauler Swine {4}{R}{R}
//! Creature — Boar Beast, 4/4
//!
//! Whenever this creature is dealt damage, it deals that much damage to each player.
// End of the generated card header.
// Provisional (unread 0358af710f61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoalhaulerSwine
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::DealDamage {
            to: Recipients::Players(each_player()),
            amount: Amount::Carried,
        }),
    ])
    .card();
