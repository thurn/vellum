// Generated from the card store by `just card header`: notes go below the end marker.
//! Delney, Streetwise Lookout {2}{W}
//! Legendary Creature — Human Scout, 2/2
//!
//! Creatures you control with power 2 or less can't be blocked by creatures with power 3 or
//! greater.
//! If a triggered ability of a creature you control with power 2 or less triggers, that ability
//! triggers an additional time.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DelneyStreetwiseLookout
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    power_at_most(2),
                ]),
            },
            BlockedBy::Matching(&power_at_least(3)),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggersAgain {
                sources: TriggerSources::Permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    power_at_most(2),
                ])),
                cause: TriggerCause::Any,
                spells: false,
                another: false,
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
