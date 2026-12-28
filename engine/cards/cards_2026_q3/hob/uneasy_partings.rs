// Generated from the card store by `just card header`: notes go below the end marker.
//! Uneasy Partings {3}{U}
//! Instant
//!
//! This spell costs {1} less to cast if it targets an attacking nontoken creature.
//! Target creature's owner puts it on their choice of the top or bottom of their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UneasyPartings
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Token),
                        Filter::Attacking,
                    ]),
                }),
                only: false,
            },
            SpellCost::Less(1),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&put_into_library(target(), LibraryPosition::TopOrBottom)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
