// Generated from the card store by `just card header`: notes go below the end marker.
//! Jackal Pup {R}
//! Creature — Jackal, 2/1
//!
//! Whenever this creature is dealt damage, it deals that much damage to you.
// End of the generated card header.
// Provisional (unread d3adc5b08367, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JackalPup
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::DealDamage {
            to: Recipients::Players(you()),
            amount: Amount::Carried,
        }),
    ])
    .card();
