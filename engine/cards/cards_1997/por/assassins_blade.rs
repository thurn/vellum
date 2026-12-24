// Generated from the card store by `just card header`: notes go below the end marker.
//! Assassin's Blade {1}{B}
//! Instant
//!
//! Cast this spell only during the declare attackers step and only if you've been attacked this
//! step.
//! Destroy target nonblack attacking creature.
// End of the generated card header.
// Provisional (unread 3dae5bac3af3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AssassinsBlade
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
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
                Filter::Attacking,
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
