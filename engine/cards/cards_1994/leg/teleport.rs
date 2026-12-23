// Generated from the card store by `just card header`: notes go below the end marker.
//! Teleport {U}{U}{U}
//! Instant
//!
//! Cast this spell only during the declare attackers step.
//! Target creature can't be blocked this turn.
// End of the generated card header.
// Phase draft 655fe2eae64e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Teleport
    .cast_only_if(&Condition::During {
        turn: None,
        point: TurnPoint::Step(TurnStep::DeclareAttackers),
    })
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
