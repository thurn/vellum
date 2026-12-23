// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorching Winds {R}
//! Instant
//!
//! Cast this spell only during the declare attackers step and only if you've been attacked this
//! step.
//! Scorching Winds deals 1 damage to each attacking creature.
// End of the generated card header.
// Phase draft b32fae1a1046: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScorchingWinds
    .cast_only_if(&Condition::All(&[
        Condition::During {
            turn: None,
            point: TurnPoint::Step(TurnStep::DeclareAttackers),
        },
        Condition::BeenAttackedThisStep(Players::You),
    ]))
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ]))),
        amount: Amount::Fixed(1),
    })])
    .card();
