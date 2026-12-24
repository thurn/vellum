// Generated from the card store by `just card header`: notes go below the end marker.
//! Astral Steel {2}{W}
//! Instant
//!
//! Target creature gets +1/+2 until end of turn.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose
//! new targets for the copies.)
// End of the generated card header.
// Provisional (unread 76dc698a4069, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AstralSteel
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 2)],
                Duration::EndOfTurn,
            )),
        Ability::storm(),
    ])
    .card();
