// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiteful Shadows {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature is dealt damage, it deals that much damage to its controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::SpitefulShadows
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::is_dealt_damage(Subject::AttachedTo, false)).effect(
            &damage_from(
                Objects::TriggeredOn,
                &Recipients::Players(Players::ControllerOf(Objects::TriggeredOn)),
                Amount::Carried,
            ),
        ),
    ])
    .card();
