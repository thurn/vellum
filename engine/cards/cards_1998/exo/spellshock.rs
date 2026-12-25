// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellshock {2}{R}
//! Enchantment
//!
//! Whenever a player casts a spell, this enchantment deals 2 damage to that player.
// End of the generated card header.
// Provisional (unread 239ba8bfbd77, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Spellshock
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Any))
            .effect(&deal_damage_to(that_player(), 2)),
    ])
    .card();
