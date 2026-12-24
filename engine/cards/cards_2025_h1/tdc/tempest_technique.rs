// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempest Technique {3}{W}
//! Enchantment — Aura
//!
//! Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose
//! new targets for the copies. Copies become tokens.)
//! Enchant creature you control
//! Enchanted creature gets +1/+1 for each enchantment you control.
// End of the generated card header.
// Provisional (unread 9263f1973702, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempestTechnique
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::storm(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                ]))),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();
