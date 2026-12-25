// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiteful Prankster {2}{R}
//! Creature — Devil, 3/2
//!
//! During your turn, this creature has first strike.
//! Whenever another creature dies, this creature deals 1 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread 3dd689fad8e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpitefulPrankster
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::triggered(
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
        .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
