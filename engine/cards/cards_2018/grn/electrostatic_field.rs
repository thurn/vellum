// Generated from the card store by `just card header`: notes go below the end marker.
//! Electrostatic Field {1}{R}
//! Creature — Wall, 0/4
//!
//! Defender
//! Whenever you cast an instant or sorcery spell, this creature deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (unread 031aa3c48d2a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElectrostaticField
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
        ),
    ])
    .card();
