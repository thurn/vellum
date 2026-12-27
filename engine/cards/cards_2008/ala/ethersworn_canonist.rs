// Generated from the card store by `just card header`: notes go below the end marker.
//! Ethersworn Canonist {1}{W}
//! Artifact Creature — Human Cleric, 2/2
//!
//! Each player who has cast a nonartifact spell this turn can't cast additional nonartifact spells.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtherswornCanonist
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::SpellCap {
            spells: Filter::Not(&Filter::Types(Types::ARTIFACT)),
            limit: 1,
        },
        when: When::Never,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
