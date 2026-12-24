// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Fireslinger {R}
//! Creature — Goblin Warrior, 1/1
//!
//! {T}: This creature deals 1 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread ad83b9e848de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinFireslinger
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(1))])
    .card();
