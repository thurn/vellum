// Generated from the card store by `just card header`: notes go below the end marker.
//! Rookie Mistake {U}
//! Instant
//!
//! Until end of turn, target creature gets +0/+2 and another target creature gets -2/-0.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RookieMistake
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(0, 2)],
                Duration::EndOfTurn,
            ),
            modify(
                nth_target(1),
                &[Modification::ModifyPt(-2, 0)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
