// Generated from the card store by `just card header`: notes go below the end marker.
//! Welder Automaton {2}
//! Artifact Creature — Construct, 2/1
//!
//! {3}{R}: This creature deals 1 damage to each opponent.
// End of the generated card header.
// Phase draft 13ad30362dd6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WelderAutomaton
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{R}"))).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
