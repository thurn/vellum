// Generated from the card store by `just card header`: notes go below the end marker.
//! Dense Canopy {1}{G}
//! Enchantment
//!
//! Creatures with flying can block only creatures with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// The engine says "can block only" of the card's own creature alone, so the same restriction is
// said of the attackers: a creature without flying can't be blocked by a creature with flying.
pub static CARD: CardDef = Printed::DenseCanopy
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlockedBy {
            attackers: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ])),
            by: BlockedBy::Matching(&Filter::Keywords(Keywords::FLYING)),
        },
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
