// Generated from the card store by `just card header`: notes go below the end marker.
//! Shinka Gatekeeper {2}{R}
//! Creature — Ogre Warrior, 3/2
//!
//! Whenever this creature is dealt damage, it deals that much damage to you.
// End of the generated card header.
// Provisional (unread d7b38b1365c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShinkaGatekeeper
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::DealDamage {
            to: Recipients::Players(you()),
            amount: Amount::Carried,
        }),
    ])
    .card();
