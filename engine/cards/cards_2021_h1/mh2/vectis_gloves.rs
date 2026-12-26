// Generated from the card store by `just card header`: notes go below the end marker.
//! Vectis Gloves {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0 and has artifact landwalk. (It can't be blocked as long as
//! defending player controls an artifact land.)
//! Equip {2}
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_LAND: Filter =
    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]);

pub static CARD: CardDef = Printed::VectisGloves
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::DefendingPlayerControls(&ARTIFACT_LAND),
        ))
        .in_paragraph_before(),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
