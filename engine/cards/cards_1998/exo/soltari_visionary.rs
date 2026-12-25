// Generated from the card store by `just card header`: notes go below the end marker.
//! Soltari Visionary {1}{W}{W}
//! Creature — Soltari Cleric, 2/2
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Whenever this creature deals damage to a player, destroy target enchantment that player
//! controls.
// End of the generated card header.
// Provisional (unread 45d54c0a5389, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoltariVisionary
    .keywords(Keywords::SHADOW)
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_A_PLAYER)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ENCHANTMENT))
                .that_player_controls(),
        )
        .effect(&destroy(target()))])
    .card();
