// Generated from the card store by `just card header`: notes go below the end marker.
//! Zephyr Winder {1}{U}
//! Creature — Elemental, 2/1
//!
//! Flying
//! Whenever this creature deals combat damage to a player, untap up to one target creature.
// End of the generated card header.
// Provisional (unread bbff6fa452a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZephyrWinder
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::Untap(target())),
    ])
    .card();
