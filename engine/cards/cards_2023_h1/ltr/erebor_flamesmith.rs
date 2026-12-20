// Generated from the card store by `just card header`: notes go below the end marker.
//! Erebor Flamesmith {1}{R}
//! Creature — Dwarf Artificer, 2/1
//!
//! Whenever you cast an instant or sorcery spell, this creature deals 1 damage to each opponent.
// End of the generated card header.
// Phase draft a7ef3d918717: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EreborFlamesmith
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
        ),
    ])
    .card();
