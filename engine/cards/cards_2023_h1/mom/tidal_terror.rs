// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidal Terror {4}{U}{U}
//! Creature — Octopus, 5/6
//!
//! Whenever this creature attacks, you may tap two other untapped creatures you control. If you do,
//! this creature can't be blocked this turn.
//! Islandcycling {2} ({2}, Discard this card: Search your library for an Island card, reveal it,
//! put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidalTerror
    .abilities(&[
        whenever_attacks(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::Chosen(
                    CostAction::Tap,
                    Chosen {
                        zone: Zone::Battlefield,
                        filter: creature(),
                        other: true,
                        measure: Measure::Count(2),
                    },
                )]),
            ),
            if_then(
                Condition::Did,
                &change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(this()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ),
        ])),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Island)),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
