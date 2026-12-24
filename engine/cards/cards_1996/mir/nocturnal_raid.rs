// Generated from the card store by `just card header`: notes go below the end marker.
//! Nocturnal Raid {2}{B}{B}
//! Instant
//!
//! Black creatures get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 1e61fd292d49, rulings, ui): `just set debt` says what is left to settle.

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
