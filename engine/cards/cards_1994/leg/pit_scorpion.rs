// Generated from the card store by `just card header`: notes go below the end marker.
//! Pit Scorpion {2}{B}
//! Creature — Scorpion, 1/1
//!
//! Whenever this creature deals damage to a player, that player gets a poison counter. (A player
//! with ten or more poison counters loses the game.)
// End of the generated card header.
// Provisional (unread b3a5b5263007, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PitScorpion
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_A_PLAYER)
        .effect(&add_player_counters(that_player(), CounterKind::Poison, 1))])
    .card();
