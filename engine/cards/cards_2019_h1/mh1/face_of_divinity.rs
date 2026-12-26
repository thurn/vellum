// Generated from the card store by `just card header`: notes go below the end marker.
//! Face of Divinity {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2.
//! As long as another Aura is attached to enchanted creature, it has first strike and lifelink.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaceOfDivinity
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(exists(&Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Aura),
                Filter::AttachedTo(&Objects::AttachedTo),
            ]))))),
            modifications: &[Modification::AddKeywords(
                Keywords::FIRST_STRIKE.union(Keywords::LIFELINK),
            )],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
