// Generated from the card store by `just card header`: notes go below the end marker.
//! All That Glitters {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 for each artifact and/or enchantment you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AllThatGlitters
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                    Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Whose(&Players::You),
                    ]),
                ]))),
                &Amount::Count(&permanents(Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                    Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Whose(&Players::You),
                    ]),
                ]))),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();
