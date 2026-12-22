// Generated from the card store by `just card header`: notes go below the end marker.
//! Triclopean Sight {1}{W}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! When this Aura enters, untap enchanted creature.
//! Enchanted creature gets +1/+1 and has vigilance.
// End of the generated card header.
// Phase draft c7e6c88bc17c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TriclopeanSight
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&Effect::Untap(Objects::AttachedTo)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
    ])
    .card();
