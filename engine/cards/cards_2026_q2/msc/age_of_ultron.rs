// Generated from the card store by `just card header`: notes go below the end marker.
//! Age of Ultron {4}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — For each opponent, destroy up to one target nonartifact creature that player controls.
//! II — For each opponent, you create a 2/2 colorless Robot Villain artifact creature token.
//! III — Artifact creatures you control gain deathtouch until end of turn. Put a +1/+1 counter on
//! each of them.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Age of Ultron
static ROBOT_VILLAIN: CardDef = Token::RobotVillainToken.card();

pub static CARD: CardDef = Printed::AgeOfUltron
    .abilities(&[
        Ability::chapter(1)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Types(Types::ARTIFACT)),
                    ]),
                )
                .for_each_opponent(),
            )
            .effect(&destroy(target())),
        Ability::chapter(2).effect(&create_tokens_arriving(
            you(),
            &ROBOT_VILLAIN,
            Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
            Arrival::NONE,
        )),
        Ability::chapter(3).effect(&sequence(&[
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            ),
            add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).says_you()])
    .card()
    .creating(&[&ROBOT_VILLAIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
