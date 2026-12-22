// Generated from the card store by `just card header`: notes go below the end marker.
//! Zhang He, Wei General {3}{B}{B}
//! Legendary Creature — Human Soldier, 4/2
//!
//! Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
//! Whenever Zhang He attacks, each other creature you control gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft fb8e83caf9a2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZhangHeWeiGeneral
    .keywords(Keywords::HORSEMANSHIP)
    .abilities(&[whenever_attacks(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
