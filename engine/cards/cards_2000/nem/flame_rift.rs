// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame Rift {1}{R}
//! Sorcery
//!
//! Flame Rift deals 4 damage to each player.
// End of the generated card header.

use crate::prelude::*;

/// Implemented so generated scenarios deal damage to each player after a card prevents damage
/// to one, showing whom its shield covers and how much it prevents.
pub static CARD: CardDef = Printed::FlameRift
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Players(each_player()),
        amount: Amount::Fixed(4),
    })])
    .card();
