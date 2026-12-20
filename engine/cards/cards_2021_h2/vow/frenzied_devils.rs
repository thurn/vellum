// Generated from the card store by `just card header`: notes go below the end marker.
//! Frenzied Devils {4}{R}
//! Creature — Devil, 3/3
//!
//! Haste
//! Whenever you cast a noncreature spell, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 8a79600f3dfe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrenziedDevils
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
