// Generated from the card store by `just card header`: notes go below the end marker.
//! Quag Sickness {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -1/-1 for each Swamp you control.
// End of the generated card header.
// Provisional (unread 9b15e9038244, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuagSickness
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Whose(&Players::You),
                ]))),
                PtSigns::Minus,
            )],
        }),
    ])
    .card();
