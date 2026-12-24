// Generated from the card store by `just card header`: notes go below the end marker.
//! Teleport {U}{U}{U}
//! Instant
//!
//! Cast this spell only during the declare attackers step.
//! Target creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 655fe2eae64e, rulings, ui): `just set debt` says what is left to settle.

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
