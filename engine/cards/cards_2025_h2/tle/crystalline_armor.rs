// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystalline Armor {3}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 for each land you control and has trample.
// End of the generated card header.
// Phase draft a7757438bec7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrystallineArmor
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ]))),
                    PtSigns::Plus,
                ),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
    ])
    .card();
