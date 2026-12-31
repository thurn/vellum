// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Purge {2}{B}{R}
//! Sorcery
//!
//! This spell costs 3 life more to cast for each target.
//! Destroy any number of target creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianPurge
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LifePerTarget(3),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec {
                count: u8::MAX,
                optional: true,
                ..TargetSpec::creature()
            })
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
