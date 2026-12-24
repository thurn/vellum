// Generated from the card store by `just card header`: notes go below the end marker.
//! Warrior's Stand {1}{W}
//! Instant
//!
//! Cast this spell only during the declare attackers step and only if you've been attacked this
//! step.
//! Creatures you control get +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 540175022d9d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarriorsStand
    .cast_only_if(&Condition::All(&[
        Condition::During {
            turn: None,
            point: TurnPoint::Step(TurnStep::DeclareAttackers),
        },
        Condition::BeenAttackedThisStep(Players::You),
    ]))
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
