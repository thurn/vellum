// Generated from the card store by `just card header`: notes go below the end marker.
//! Command of Unsummoning {2}{U}
//! Instant
//!
//! Cast this spell only during the declare attackers step and only if you've been attacked this
//! step.
//! Return one or two target attacking creatures to their owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommandOfUnsummoning
    .cast_only_if(&Condition::All(&[
        Condition::During {
            turn: None,
            point: TurnPoint::Step(TurnStep::DeclareAttackers),
        },
        Condition::BeenAttackedThisStep(Players::You),
    ]))
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            )
            .range(1, 2),
        )
        .effect(&return_to_hand(target()))])
    .card();
