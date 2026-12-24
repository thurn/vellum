// Generated from the card store by `just card header`: notes go below the end marker.
//! Vulshok Replica {3}
//! Artifact Creature — Berserker, 3/1
//!
//! {1}{R}, Sacrifice this creature: It deals 3 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread a392f82b8f73, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VulshokReplica
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
