// Generated from the card store by `just card header`: notes go below the end marker.
//! Spear Spewer {R}
//! Creature — Goblin Warrior, 0/2
//!
//! Defender
//! {T}: This creature deals 1 damage to each player.
// End of the generated card header.
// Phase draft dc3843b681b0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpearSpewer
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::TAP).effect(&Effect::DealDamage {
        to: Recipients::Players(each_player()),
        amount: Amount::Fixed(1),
    })])
    .card();
