// Generated from the card store by `just card header`: notes go below the end marker.
//! Almost Perfect {4}{G}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has base power and toughness 9/10 and has indestructible.
// End of the generated card header.
// Phase draft 66881aa87451: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlmostPerfect
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::SetBasePt(&Amount::Fixed(9), &Amount::Fixed(10)),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
        }),
    ])
    .card();
