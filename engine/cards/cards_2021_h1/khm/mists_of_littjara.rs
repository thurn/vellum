// Generated from the card store by `just card header`: notes go below the end marker.
//! Mists of Littjara {1}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature or Vehicle
//! Enchanted creature gets -3/-0.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistsOfLittjara
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Vehicle),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-3, 0)],
        }),
    ])
    .card();
