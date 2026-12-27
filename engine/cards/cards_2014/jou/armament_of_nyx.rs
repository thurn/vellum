// Generated from the card store by `just card header`: notes go below the end marker.
//! Armament of Nyx {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has double strike as long as it's an enchantment. Otherwise, prevent all
//! damage that would be dealt by enchanted creature. (A creature with double strike deals both
//! first-strike and regular combat damage.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const IS_ENCHANTMENT: Condition =
    Condition::Is(Objects::AttachedTo, Filter::Types(Types::ENCHANTMENT));
const NOT_ENCHANTMENT: Condition = Condition::Not(&IS_ENCHANTMENT);

pub static CARD: CardDef = Printed::ArmamentOfNyx
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(IS_ENCHANTMENT),
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PreventDamageBy {
                combat_only: false,
                source: Filter::OneOf(&Objects::AttachedTo),
            },
            when: When::AsUsual,
        })
        .only_if(&NOT_ENCHANTMENT),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
