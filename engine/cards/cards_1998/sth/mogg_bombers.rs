// Generated from the card store by `just card header`: notes go below the end marker.
//! Mogg Bombers {3}{R}
//! Creature — Goblin, 3/4
//!
//! When another creature enters, sacrifice this creature and it deals 3 damage to target player or
//! planeswalker.
// End of the generated card header.
// Provisional (unread 45dd9a6915ff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoggBombers
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .target(&TargetSpec::one(
        TargetKind::PermanentOrPlayer,
        Filter::Types(Types::PLANESWALKER),
    ))
    .effect(&sequence(&[
        sacrifice(this()),
        deal_damage_to_any_target(3),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
