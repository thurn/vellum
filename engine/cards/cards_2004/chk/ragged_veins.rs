// Generated from the card store by `just card header`: notes go below the end marker.
//! Ragged Veins {1}{B}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Whenever enchanted creature is dealt damage, its controller loses that much life.
// End of the generated card header.
// Provisional (unread 0ce56a59299e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaggedVeins
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::is_dealt_damage(
            vellum_card::Subject::AttachedTo,
            false,
        ))
        .effect(&Effect::LoseLife {
            player: controller_of(that_card()),
            amount: Amount::Carried,
        }),
    ])
    .card();
