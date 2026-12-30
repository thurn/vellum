// Generated from the card store by `just card header`: notes go below the end marker.
//! Predatory Impetus {4}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3, must be blocked if able, and is goaded. (It attacks each combat
//! if able and attacks a player other than you if able.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PredatoryImpetus
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBeBlocked(Objects::AttachedTo),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::GoadedMatching(Objects::AttachedTo),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
