// Generated from the card store by `just card header`: notes go below the end marker.
//! Armored Ascension {3}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 for each Plains you control and has flying.
// End of the generated card header.
// Phase draft e47c3e1dac01: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmoredAscension
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Plains),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Plains),
                        Filter::Whose(&Players::You),
                    ]))),
                    PtSigns::Plus,
                ),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
