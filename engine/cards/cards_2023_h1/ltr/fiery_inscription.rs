// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Inscription {2}{R}
//! Enchantment
//!
//! When this enchantment enters, the Ring tempts you.
//! Whenever you cast an instant or sorcery spell, this enchantment deals 2 damage to each opponent.
// End of the generated card header.
// Phase draft d15f4ad1441f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieryInscription
    .abilities(&[
        when_enters(&ring_tempts(you())),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(2),
            },
        ),
    ])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
