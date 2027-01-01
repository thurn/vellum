// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Train Heist {R}
//! Instant
//!
//! Spree (Choose one or more additional costs.)
//! + {2}{R} — Untap all creatures you control. If it's your combat phase, there is an additional
//!   combat phase after this phase.
//! + {2} — Creatures you control get +1/+0 and gain first strike until end of turn.
//! + {R} — Choose target opponent. Whenever a creature you control deals combat damage to that
//!   player this turn, create a tapped Treasure token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::GreatTrainHeist
    .abilities(&[
        Ability::modal(&Modal::spree(&[
            Mode::new(
                &sequence(&[
                    Effect::Untap(permanents(creature_you_control())),
                    if_then(
                        Condition::During {
                            turn: Some(Players::You),
                            point: TurnPoint::Phase(TurnPhase::Combat),
                        },
                        &Effect::Turn(TurnEffect::AdditionalPhases {
                            after: TurnPhase::Combat,
                            phases: &[TurnPhase::Combat],
                            only: None,
                        }),
                    ),
                ]),
                &[],
            )
            .costed(mana("{2}{R}"), None),
            Mode::new(
                &modify(
                    permanents(creature_you_control()),
                    &[
                        Modification::ModifyPt(1, 0),
                        Modification::AddKeywords(Keywords::FIRST_STRIKE),
                    ],
                    Duration::EndOfTurn,
                ),
                &[],
            )
            .costed(mana("{2}"), None),
            Mode::new(
                &grant_trigger_about(1, target_player()),
                &[TargetSpec::opponent()],
            )
            .costed(mana("{R}"), None),
        ])),
        Ability::triggered(
            &Trigger::deals_damage(
                Subject::A(creature_you_control()),
                Dealing::Combat,
                DealtTo::Player,
            )
            .whose(Players::ThatPlayer)
            .until(Duration::EndOfTurn),
        )
        .effect(&create_tapped_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE]);
