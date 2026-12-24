// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon's Prey {2}{B}
//! Instant
//!
//! This spell costs {2} more to cast if it targets a Dragon.
//! Destroy target creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "It targets a Dragon."
const TARGETS_A_DRAGON: Filter = Filter::Targets {
    what: &Recipients::Permanents(permanents(Filter::Subtype(Subtype::Dragon))),
    only: false,
};

pub static CARD: CardDef = Printed::DragonsPrey
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            TARGETS_A_DRAGON,
            SpellCost::More(2),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
