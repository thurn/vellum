// Generated from the card store by `just card header`: notes go below the end marker.
//! Fractured Loyalty {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature becomes the target of a spell or ability, that spell or ability's
//! controller gains control of that creature. (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FracturedLoyalty
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&modify(
            Objects::AttachedTo,
            &[Modification::ControlBy(
                &const { controller_of(Objects::TriggeredOn) },
            )],
            Duration::Indefinite,
        )),
    ])
    .card();
