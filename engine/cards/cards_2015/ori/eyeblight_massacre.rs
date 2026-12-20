// Generated from the card store by `just card header`: notes go below the end marker.
//! Eyeblight Massacre {2}{B}{B}
//! Sorcery
//!
//! Non-Elf creatures get -2/-2 until end of turn.
// End of the generated card header.
// Phase draft 2c13a3fb6c1f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
