// Generated from the card store by `just card header`: notes go below the end marker.
//! Champion's Victory {U}
//! Instant
//!
//! Cast this spell only during the declare attackers step and only if you've been attacked this
//! step.
//! Return target attacking creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 87fce2a1ab66, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChampionsVictory
    .cast_only_if(&Condition::All(&[
        Condition::During {
            turn: None,
            point: TurnPoint::Step(TurnStep::DeclareAttackers),
        },
        Condition::BeenAttackedThisStep(Players::You),
    ]))
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
