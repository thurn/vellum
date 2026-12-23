// Generated from the card store by `just card header`: notes go below the end marker.
//! Dire Downdraft {3}{U}
//! Instant
//!
//! This spell costs {1} less to cast if it targets an attacking or tapped creature.
//! Target creature's owner puts it on their choice of the top or bottom of their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DireDowndraft
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(permanents(Filter::All(&[
                    creature(),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Tapped]),
                ]))),
                only: false,
            },
            SpellCost::Less(1),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&put_into_library(target(), LibraryPosition::TopOrBottom)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
