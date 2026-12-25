// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Link {1}{W}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature deals damage, you gain that much life.
//! Whenever enchanted creature is dealt damage, you gain that much life.
// End of the generated card header.
// Provisional (unread 5f93634a19f3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SoulLink
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Any,
            DealtTo::Anything,
        ))
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
        Ability::triggered(&Trigger::is_dealt_damage(
            vellum_card::Subject::AttachedTo,
            false,
        ))
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();
