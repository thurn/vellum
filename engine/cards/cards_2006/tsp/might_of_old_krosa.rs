// Generated from the card store by `just card header`: notes go below the end marker.
//! Might of Old Krosa {G}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. If you cast this spell during your main phase,
//! that creature gets +4/+4 until end of turn instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MAIN_PHASE: Condition = Condition::AsCast(&Condition::During {
    turn: Some(Players::You),
    point: TurnPoint::Phase(TurnPhase::Main),
});

pub static CARD: CardDef = Printed::MightOfOldKrosa
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            MAIN_PHASE,
            &modify(
                target(),
                &[Modification::ModifyPt(4, 4)],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
        ))])
    .card();
