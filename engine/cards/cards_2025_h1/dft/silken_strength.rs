// Generated from the card store by `just card header`: notes go below the end marker.
//! Silken Strength {1}{G}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature or Vehicle
//! When this Aura enters, untap enchanted permanent.
//! Enchanted permanent gets +1/+2 and has reach.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilkenStrength
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Vehicle),
        ]))),
        when_enters(&Effect::Untap(Objects::AttachedTo)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 2),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
    ])
    .card();
