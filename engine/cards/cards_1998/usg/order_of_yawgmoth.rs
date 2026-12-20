// Generated from the card store by `just card header`: notes go below the end marker.
//! Order of Yawgmoth {2}{B}{B}
//! Creature — Phyrexian Zombie Knight, 2/2
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! Whenever this creature deals damage to a player, that player discards a card.
// End of the generated card header.
// Phase draft 52ea52cedeed: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrderOfYawgmoth
    .keywords(Keywords::FEAR)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_A_PLAYER).effect(&discard(that_player(), 1))
    ])
    .card();
