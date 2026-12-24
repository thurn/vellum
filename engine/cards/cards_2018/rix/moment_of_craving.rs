// Generated from the card store by `just card header`: notes go below the end marker.
//! Moment of Craving {1}{B}
//! Instant
//!
//! Target creature gets -2/-2 until end of turn. You gain 2 life.
// End of the generated card header.
// Provisional (unread 595f4de834b6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MomentOfCraving
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            gain_life(you(), 2),
        ]))])
    .card();
