// Generated from the card store by `just card header`: notes go below the end marker.
//! Blind Creeper {1}{B}
//! Creature — Zombie Beast, 3/3
//!
//! Whenever a player casts a spell, this creature gets -1/-1 until end of turn.
// End of the generated card header.
// Phase draft 77d1505ac3d6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlindCreeper
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Any)).effect(&modify(
            this(),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
