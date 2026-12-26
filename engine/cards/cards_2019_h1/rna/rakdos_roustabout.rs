// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Roustabout {1}{B}{R}
//! Creature — Ogre Warrior, 3/2
//!
//! Whenever this creature becomes blocked, it deals 1 damage to the player or planeswalker it's
//! attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakdosRoustabout
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&Effect::DealDamage {
            to: Recipients::AttackedBy(this()),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
