// Generated from the card store by `just card header`: notes go below the end marker.
//! Akki Underminer {3}{R}
//! Creature — Goblin Rogue Shaman, 1/1
//!
//! Whenever this creature deals combat damage to a player, that player sacrifices a permanent of
//! their choice.
// End of the generated card header.
// Provisional (unread b49dd2d8e108, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::AkkiUnderminer
        .abilities(&[
            Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                .effect(&sacrifice_chosen(that_player(), Filter::Any, 1)),
        ])
        .card();
