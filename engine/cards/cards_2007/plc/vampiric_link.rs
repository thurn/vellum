// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampiric Link {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature deals damage, you gain that much life.
// End of the generated card header.
// Phase draft 7db3587a0ae7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
