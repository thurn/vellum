// Generated from the card store by `just card header`: notes go below the end marker.
//! Marsh Viper {3}{G}
//! Creature — Snake, 1/2
//!
//! Whenever this creature deals damage to a player, that player gets two poison counters. (A player
//! with ten or more poison counters loses the game.)
// End of the generated card header.
// Provisional (unread 174e6ed00426, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarshViper
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_A_PLAYER)
        .effect(&add_player_counters(that_player(), CounterKind::Poison, 2))])
    .card();
