// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampiric Link {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature deals damage, you gain that much life.
// End of the generated card header.
// Provisional (unread 7db3587a0ae7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::VampiricLink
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
    ])
    .card();
