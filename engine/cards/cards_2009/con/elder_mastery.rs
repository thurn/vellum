// Generated from the card store by `just card header`: notes go below the end marker.
//! Elder Mastery {3}{U}{B}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3 and has flying.
//! Whenever enchanted creature deals damage to a player, that player discards two cards.
// End of the generated card header.
// Phase draft 3af20a44f85b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::ElderMastery
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Any,
            DealtTo::Player,
        ))
        .effect(&discard(that_player(), 2)),
    ])
    .card();
