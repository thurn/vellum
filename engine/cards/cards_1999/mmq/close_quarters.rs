// Generated from the card store by `just card header`: notes go below the end marker.
//! Close Quarters {2}{R}{R}
//! Enchantment
//!
//! Whenever a creature you control becomes blocked, this enchantment deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 32a3115ce088, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesBlocked { by: None },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CloseQuarters
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
