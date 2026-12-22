// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Ringleader {4}{B}{R}
//! Creature — Skeleton Warrior, 3/1
//!
//! First strike
//! Whenever this creature deals combat damage to a player, that player discards a card at random.
//! {B}: Regenerate this creature.
// End of the generated card header.
// Phase draft a61d0c23e768: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakdosRingleader
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&discard_at_random(that_player(), Amount::Fixed(1))),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this())),
    ])
    .card();
