// Generated from the card store by `just card header`: notes go below the end marker.
//! Deep Wood {1}{G}
//! Instant
//!
//! Cast this spell only during the declare attackers step and only if you've been attacked this
//! step.
//! Prevent all damage that would be dealt to you this turn by attacking creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepWood
    .cast_only_if(&Condition::All(&[
        Condition::During {
            turn: None,
            point: TurnPoint::Step(TurnStep::DeclareAttackers),
        },
        Condition::BeenAttackedThisStep(Players::You),
    ]))
    .abilities(&[Ability::spell().effect(&prevent_damage(
        Recipients::Players(you()),
        Prevention::AllFromSources,
        Some(&Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        PreventSide::To,
        false,
    ))])
    .card();
