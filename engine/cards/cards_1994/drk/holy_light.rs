// Generated from the card store by `just card header`: notes go below the end marker.
//! Holy Light {2}{W}
//! Instant
//!
//! Nonwhite creatures get -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 47b75fb5a451, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HolyLight
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Colors(Colors::WHITE)),
        ])),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])
    .card();
