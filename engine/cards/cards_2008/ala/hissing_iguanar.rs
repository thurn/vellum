// Generated from the card store by `just card header`: notes go below the end marker.
//! Hissing Iguanar {2}{R}
//! Creature — Lizard, 3/1
//!
//! Whenever another creature dies, you may have this creature deal 1 damage to target player or
//! planeswalker.
// End of the generated card header.
// Provisional (unread b807a2609095, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HissingIguanar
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
    .effect(&may(you(), &deal_damage_to_any_target(1)))])
    .card();
