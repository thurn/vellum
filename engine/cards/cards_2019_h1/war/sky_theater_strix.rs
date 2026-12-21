// Generated from the card store by `just card header`: notes go below the end marker.
//! Sky Theater Strix {1}{U}
//! Creature — Bird, 1/2
//!
//! Flying
//! Whenever you cast a noncreature spell, this creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft df60626ba2aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyTheaterStrix
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
