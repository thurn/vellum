// Generated from the card store by `just card header`: notes go below the end marker.
//! Rage Thrower {5}{R}
//! Creature — Human Shaman, 4/2
//!
//! Whenever another creature dies, this creature deals 2 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread 6b23a9985c4a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RageThrower
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .target(&TargetSpec::one(
        TargetKind::PermanentOrPlayer,
        Filter::Types(Types::PLANESWALKER),
    ))
    .effect(&deal_damage_to_any_target(2))])
    .card();
