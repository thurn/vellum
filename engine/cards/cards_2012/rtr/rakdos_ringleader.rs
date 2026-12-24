// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Ringleader {4}{B}{R}
//! Creature — Skeleton Warrior, 3/1
//!
//! First strike
//! Whenever this creature deals combat damage to a player, that player discards a card at random.
//! {B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread a61d0c23e768, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakdosRingleader
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&discard_at_random(that_player(), Amount::Fixed(1))),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this())),
    ])
    .card();
