// Generated from the card store by `just card header`: notes go below the end marker.
//! Grakk the Pacifist {1}{W}
//! Legendary Creature — Orc, 4/3
//!
//! Grakk can't attack or block.
//! Whenever you cast an Aura spell that targets a creature an opponent controls, draw a card. This
//! ability triggers only once each turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrakkThePacifist
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::All(&[
                Filter::Subtype(Subtype::Aura),
                Filter::Targets {
                    what: &Recipients::Permanents(Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::EachOpponent),
                        ]),
                    }),
                    only: false,
                },
            ]),
        ))
        .triggers_once_each_turn()
        .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
