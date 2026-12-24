// Generated from the card store by `just card header`: notes go below the end marker.
//! Blind Creeper {1}{B}
//! Creature — Zombie Beast, 3/3
//!
//! Whenever a player casts a spell, this creature gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 77d1505ac3d6, rulings, ui): `just set debt` says what is left to settle.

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
