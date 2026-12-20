// Generated from the card store by `just card header`: notes go below the end marker.
//! Crackling Cyclops {2}{R}
//! Creature — Cyclops Wizard, 0/4
//!
//! Whenever you cast a noncreature spell, this creature gets +3/+0 until end of turn.
// End of the generated card header.
// Phase draft e3d88250c0ce: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CracklingCyclops
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&modify(
            this(),
            &[Modification::ModifyPt(3, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
