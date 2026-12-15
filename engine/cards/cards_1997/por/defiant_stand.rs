// Generated from the card store by `just card header`: notes go below the end marker.
//! Defiant Stand {1}{W}
//! Instant
//!
//! Cast this spell only during the declare attackers step and only if you've been attacked this
//! step.
//! Target creature gets +1/+3 until end of turn. Untap that creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefiantStand
    .cast_only_if(&Condition::All(&[
        during(None, TurnPoint::Step(TurnStep::DeclareAttackers)),
        Condition::BeenAttackedThisStep(Players::You),
    ]))
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 3)],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
