// Generated from the card store by `just card header`: notes go below the end marker.
//! Coalition Flag {W}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! Enchanted creature is a Flagbearer.
//! While an opponent is choosing targets as part of casting a spell they control or activating an
//! ability they control, that player must choose at least one Flagbearer on the battlefield if
//! able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoalitionFlag
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::SetSubtype(Subtype::Flagbearer)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::MustTarget(permanents(Filter::Subtype(Subtype::Flagbearer))),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
