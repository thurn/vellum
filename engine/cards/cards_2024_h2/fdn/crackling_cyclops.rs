// Generated from the card store by `just card header`: notes go below the end marker.
//! Crackling Cyclops {2}{R}
//! Creature — Cyclops Wizard, 0/4
//!
//! Whenever you cast a noncreature spell, this creature gets +3/+0 until end of turn.
// End of the generated card header.
// Provisional (unread e3d88250c0ce, rulings, ui): `just set debt` says what is left to settle.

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
