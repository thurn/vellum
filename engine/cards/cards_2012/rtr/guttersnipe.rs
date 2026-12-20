// Generated from the card store by `just card header`: notes go below the end marker.
//! Guttersnipe {2}{R}
//! Creature — Goblin Shaman, 2/2
//!
//! Whenever you cast an instant or sorcery spell, this creature deals 2 damage to each opponent.
// End of the generated card header.
// Phase draft b4b23a081db8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Guttersnipe
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(2),
            },
        ),
    ])
    .card();
