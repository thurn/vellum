// Generated from the card store by `just card header`: notes go below the end marker.
//! Howling Fury {2}{B}
//! Sorcery
//!
//! Target creature gets +4/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 68edb19d010b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HowlingFury
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(4, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
