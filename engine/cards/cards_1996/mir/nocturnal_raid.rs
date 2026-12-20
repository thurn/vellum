// Generated from the card store by `just card header`: notes go below the end marker.
//! Nocturnal Raid {2}{B}{B}
//! Instant
//!
//! Black creatures get +2/+0 until end of turn.
// End of the generated card header.
// Phase draft 1e61fd292d49: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NocturnalRaid
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::BLACK),
        ])),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
