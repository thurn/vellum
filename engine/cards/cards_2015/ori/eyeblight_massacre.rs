// Generated from the card store by `just card header`: notes go below the end marker.
//! Eyeblight Massacre {2}{B}{B}
//! Sorcery
//!
//! Non-Elf creatures get -2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 2c13a3fb6c1f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyeblightMassacre
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Elf)),
        ])),
        &[Modification::ModifyPt(-2, -2)],
        Duration::EndOfTurn,
    ))])
    .card();
