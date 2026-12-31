// Generated from the card store by `just card header`: notes go below the end marker.
//! Errantry {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+0 and can only attack alone.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Errantry
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 0)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OnlyAttacksAlone(Objects::AttachedTo),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
