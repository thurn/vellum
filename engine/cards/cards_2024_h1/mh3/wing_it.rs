// Generated from the card store by `just card header`: notes go below the end marker.
//! Wing It {1}{W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. Put a flying counter on it. Scry 1.
// End of the generated card header.
// Provisional (unread 748050bf6654, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingIt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            add_counters(target(), CounterKind::Flying, 1),
            scry(you(), 1),
        ]))])
    .card();
