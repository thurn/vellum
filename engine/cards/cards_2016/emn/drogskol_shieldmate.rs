// Generated from the card store by `just card header`: notes go below the end marker.
//! Drogskol Shieldmate {2}{W}
//! Creature — Spirit Soldier, 2/3
//!
//! Flash
//! When this creature enters, other creatures you control get +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 867cefdfb3c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrogskolShieldmate
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        &[Modification::ModifyPt(0, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
