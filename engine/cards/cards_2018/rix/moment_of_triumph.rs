// Generated from the card store by `just card header`: notes go below the end marker.
//! Moment of Triumph {W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. You gain 2 life.
// End of the generated card header.
// Provisional (unread bc1a8bcb75a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MomentOfTriumph
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            gain_life(you(), 2),
        ]))])
    .card();
