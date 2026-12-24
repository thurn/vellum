// Generated from the card store by `just card header`: notes go below the end marker.
//! Stronghold Rats {2}{B}
//! Creature — Rat, 2/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Whenever this creature deals combat damage to a player, each player discards a card.
// End of the generated card header.
// Provisional (unread 4536ab7254e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrongholdRats
    .keywords(Keywords::SHADOW)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&discard(each_player(), 1)),
    ])
    .card();
