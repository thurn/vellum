// Generated from the card store by `just card header`: notes go below the end marker.
//! Tragic Trajectory {B}
//! Sorcery
//!
//! Target creature gets -2/-2 until end of turn.
//! Void — That creature gets -10/-10 until end of turn instead if a nonland permanent left the
//! battlefield this turn or a spell was warped this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TragicTrajectory
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::VOID,
            &modify(
                target(),
                &[Modification::ModifyPt(-10, -10)],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
        ))])
    .card();
