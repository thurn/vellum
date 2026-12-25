// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonethorn Valesk {4}{R}
//! Creature — Beast, 4/2
//!
//! Whenever a permanent is turned face up, this creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 269b9f408748, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BonethornValesk
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                TriggerEvent::TurnedFaceUp,
                vellum_card::Subject::A(Filter::Any),
            )
        },
    )
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();
