// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Driver {2}{B}
//! Creature — Phyrexian Zombie Mercenary, 1/1
//!
//! When this creature enters, other Mercenary creatures get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 8056df6bed30, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianDriver
    .abilities(&[when_enters(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Mercenary),
        ]))),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
