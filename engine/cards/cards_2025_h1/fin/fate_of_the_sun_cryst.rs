// Generated from the card store by `just card header`: notes go below the end marker.
//! Fate of the Sun-Cryst {4}{W}
//! Instant
//!
//! This spell costs {2} less to cast if it targets a tapped creature.
//! Destroy target nonland permanent.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "It targets a tapped creature."
const TARGETS_A_TAPPED_CREATURE: Filter = Filter::Targets {
    what: &Recipients::Permanents(permanents(Filter::All(&[creature(), Filter::Tapped]))),
    only: false,
};

pub static CARD: CardDef = Printed::FateOfTheSunCryst
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            TARGETS_A_TAPPED_CREATURE,
            SpellCost::Less(2),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::permanent(nonland()))
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
