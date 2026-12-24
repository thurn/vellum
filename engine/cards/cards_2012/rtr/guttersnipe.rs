// Generated from the card store by `just card header`: notes go below the end marker.
//! Guttersnipe {2}{R}
//! Creature — Goblin Shaman, 2/2
//!
//! Whenever you cast an instant or sorcery spell, this creature deals 2 damage to each opponent.
// End of the generated card header.
// Provisional (unread b4b23a081db8, rulings, ui): `just set debt` says what is left to settle.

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
