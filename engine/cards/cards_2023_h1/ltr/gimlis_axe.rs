// Generated from the card store by `just card header`: notes go below the end marker.
//! Gimli's Axe {2}{R}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+0.
//! As long as equipped creature is legendary, it has menace. (It can't be blocked except by two or
//! more creatures.)
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GimlisAxe
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Supertypes(Supertypes::LEGENDARY),
            )),
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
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
