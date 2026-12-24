// Generated from the card store by `just card header`: notes go below the end marker.
//! Armadillo Cloak {1}{G}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has trample.
//! Whenever enchanted creature deals damage, you gain that much life.
// End of the generated card header.
// Provisional (unread 0661f7734cc5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::ArmadilloCloak
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Any,
            DealtTo::Anything,
        ))
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();
