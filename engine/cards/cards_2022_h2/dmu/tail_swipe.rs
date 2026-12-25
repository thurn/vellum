// Generated from the card store by `just card header`: notes go below the end marker.
//! Tail Swipe {G}
//! Instant
//!
//! Choose target creature you control and target creature you don't control. If you cast this spell
//! during your main phase, the creature you control gets +1/+1 until end of turn. Then those
//! creatures fight each other. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::TailSwipe
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[creature(), Filter::Not(&yours())])),
        ])
        .effect(&sequence(&[
            if_then(
                Condition::AsCast(&Condition::During {
                    turn: Some(Players::You),
                    point: TurnPoint::Phase(TurnPhase::Main),
                }),
                &modify(
                    target(),
                    &[Modification::ModifyPt(1, 1)],
                    Duration::EndOfTurn,
                ),
            ),
            Effect::Fight(target(), nth_target(1)),
        ]))])
    .card();
