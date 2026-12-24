// Generated from the card store by `just card header`: notes go below the end marker.
//! Bleed Dry {2}{B}{B}
//! Instant
//!
//! Target creature gets -13/-13 until end of turn. If that creature would die this turn, exile it
//! instead.
// End of the generated card header.
// Phase draft df5c4f293c56: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BleedDry
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-13, -13)],
                Duration::EndOfTurn,
            ),
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .card();
