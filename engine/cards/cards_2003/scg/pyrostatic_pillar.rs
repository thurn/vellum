// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyrostatic Pillar {1}{R}
//! Enchantment
//!
//! Whenever a player casts a spell with mana value 3 or less, this enchantment deals 2 damage to
//! that player.
// End of the generated card header.
// Provisional (unread bfcb97f2479b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyrostaticPillar
    .abilities(&[Ability::triggered(
        &const { Trigger::casts(each_player(), mana_value_at_most(3)) },
    )
    .effect(&deal_damage_to(that_player(), 2))])
    .card();
