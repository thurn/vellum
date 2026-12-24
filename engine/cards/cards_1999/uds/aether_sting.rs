// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Sting {3}{R}
//! Enchantment
//!
//! Whenever an opponent casts a creature spell, this enchantment deals 1 damage to that player.
// End of the generated card header.
// Provisional (unread 4ab8350c3714, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherSting
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&deal_damage_to(that_player(), 1))])
    .card();
