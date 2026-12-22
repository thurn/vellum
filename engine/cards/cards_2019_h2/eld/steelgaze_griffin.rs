// Generated from the card store by `just card header`: notes go below the end marker.
//! Steelgaze Griffin {4}{U}
//! Creature — Griffin, 2/4
//!
//! Flying
//! Whenever you draw your second card each turn, this creature gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft 16396159e871: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteelgazeGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) }).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
