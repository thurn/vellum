// Generated from the card store by `just card header`: notes go below the end marker.
//! Ethereal Armor {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 for each enchantment you control and has first strike.
// End of the generated card header.
// Provisional (unread e946e7186099, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtherealArmor
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Whose(&Players::You),
                    ]))),
                    PtSigns::Plus,
                ),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
    ])
    .card();
