// Generated from the card store by `just card header`: notes go below the end marker.
//! Titan's Strength {R}
//! Instant
//!
//! Target creature gets +3/+1 until end of turn. Scry 1. (Look at the top card of your library. You
//! may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 0fa0e7c89924, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TitansStrength
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 1)],
                Duration::EndOfTurn,
            ),
            scry(you(), 1),
        ]))])
    .card();
