// Generated from the card store by `just card header`: notes go below the end marker.
//! Inordinate Rage {1}{R}
//! Instant
//!
//! Target creature gets +3/+2 until end of turn. Scry 1.
// End of the generated card header.
// Provisional (unread 7dfd59a1e935, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InordinateRage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 2)],
                Duration::EndOfTurn,
            ),
            scry(you(), 1),
        ]))])
    .card();
