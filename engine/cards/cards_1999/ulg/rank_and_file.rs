// Generated from the card store by `just card header`: notes go below the end marker.
//! Rank and File {2}{B}{B}
//! Creature — Zombie, 3/3
//!
//! When this creature enters, green creatures get -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 92173bf505b0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RankAndFile
    .abilities(&[when_enters(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::GREEN),
        ])),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])
    .card();
