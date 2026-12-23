// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit Link {W}
//! Enchantment — Aura
//!
//! Enchant creature (Target a creature as you cast this. This card enters attached to that
//! creature.)
//! Whenever enchanted creature deals damage, you gain that much life.
// End of the generated card header.
// Phase draft 1c6b066681ab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SpiritLink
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
