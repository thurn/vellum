// Generated from the card store by `just card header`: notes go below the end marker.
//! Steal Strength {1}{B}
//! Instant
//!
//! Target creature gets +1/+1 until end of turn. Another target creature gets -1/-1 until end of
//! turn.
// End of the generated card header.
// Provisional (unread 9761d71bb674, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StealStrength
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            modify(
                nth_target(1),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
