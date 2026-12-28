// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian's Magemark {2}{W}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Creatures you control that are enchanted get +1/+1.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENCHANTED_FILTER: Filter =
    Filter::All(&[creature(), yours(), Filter::Enchanted { ours: false }]);
const ENCHANTED: Objects = permanents(ENCHANTED_FILTER);

pub static CARD: CardDef = Printed::GuardiansMagemark
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: ENCHANTED,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
