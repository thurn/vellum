// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Beating {3}{R}{R}
//! Instant
//!
//! Cast this spell only during combat on your turn.
//! Choose one —
//! • Creatures you control gain double strike until end of turn.
//! • Untap all creatures you control. After this phase, there is an additional combat phase.
//! Entwine {1}{R} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavageBeating
    .cast_only_if(&Condition::During {
        turn: Some(Players::You),
        point: TurnPoint::Phase(TurnPhase::Combat),
    })
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                permanents(creature_you_control()),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(
            &sequence(&[
                Effect::Untap(permanents(creature_you_control())),
                Effect::Turn(TurnEffect::AdditionalPhases {
                    after: TurnPhase::Combat,
                    phases: &[TurnPhase::Combat],
                    only: None,
                }),
            ]),
            &[],
        ),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{1}{R}"),
        parts: &[],
    }])
    .card();
