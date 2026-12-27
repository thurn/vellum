// Generated from the card store by `just card header`: notes go below the end marker.
//! Droning Bureaucrats {3}{W}
//! Creature — Human Advisor, 1/4
//!
//! {X}, {T}: Each creature with mana value X can't attack or block this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WITH_MANA_VALUE_X: Objects = permanents(Filter::All(&[
    creature(),
    Filter::stat(
        Stat::ManaValue,
        Comparison::Equal,
        StatValue::Amount(&Amount::X),
    ),
]));

pub static CARD: CardDef = Printed::DroningBureaucrats
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP])).effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Attack(WITH_MANA_VALUE_X),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(WITH_MANA_VALUE_X),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
