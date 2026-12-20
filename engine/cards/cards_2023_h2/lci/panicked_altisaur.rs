// Generated from the card store by `just card header`: notes go below the end marker.
//! Panicked Altisaur {4}{R}
//! Creature — Dinosaur, 4/5
//!
//! Reach
//! {T}: This creature deals 2 damage to each opponent.
// End of the generated card header.
// Phase draft 35845d5a5afe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PanickedAltisaur
    .keywords(Keywords::REACH)
    .abilities(&[Ability::activated(Cost::TAP).effect(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Fixed(2),
    })])
    .card();
