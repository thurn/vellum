// Generated from the card store by `just card header`: notes go below the end marker.
//! Winter Orb {2}
//! Artifact
//!
//! As long as this artifact is untapped, players can't untap more than one land during their untap
//! steps.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WinterOrb
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::UntapAtMost {
            permanents: Filter::Types(Types::LAND),
            limit: 1,
        },
        when: When::Never,
    })
    .only_if(&Condition::Is(this(), Filter::Not(&Filter::Tapped)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
