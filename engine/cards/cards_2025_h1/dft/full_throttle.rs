// Generated from the card store by `just card header`: notes go below the end marker.
//! Full Throttle {4}{R}{R}
//! Sorcery
//!
//! After this main phase, there are two additional combat phases.
//! At the beginning of each combat this turn, untap all creatures that attacked this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FullThrottle
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Main,
                phases: &[TurnPhase::Combat, TurnPhase::Combat],
                only: None,
            }),
            grant_trigger(1),
        ])),
        Ability::triggered(
            &Trigger::step(TurnStep::BeginningOfCombat, Players::EachPlayer)
                .until(Duration::EndOfTurn),
        )
        .effect(&Effect::Untap(permanents(Filter::All(&[
            creature(),
            Filter::AttackedThisTurn,
        ])))),
    ])
    .card();
