// Generated from the card store by `just card header`: notes go below the end marker.
//! Hero's Heirloom {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+1.
//! As long as equipped creature is legendary, it has trample and haste.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HerosHeirloom
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Supertypes(Supertypes::LEGENDARY),
            )),
            modifications: &[Modification::AddKeywords(
                Keywords::TRAMPLE.union(Keywords::HASTE),
            )],
        }),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
