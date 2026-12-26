// Generated from the card store by `just card header`: notes go below the end marker.
//! Solemnity {2}{W}
//! Enchantment
//!
//! Players can't get counters.
//! Counters can't be put on artifacts, creatures, enchantments, or lands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Solemnity
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::GetAnyCounters,
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: permanents(Filter::Types(
                    Types::ARTIFACT
                        .union(Types::CREATURE)
                        .union(Types::ENCHANTMENT)
                        .union(Types::LAND),
                )),
                rule: PermanentRule::CantGetAnyCounters,
            },
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
