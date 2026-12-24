// Generated from the card store by `just card header`: notes go below the end marker.
//! Frenzied Devils {4}{R}
//! Creature — Devil, 3/3
//!
//! Haste
//! Whenever you cast a noncreature spell, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 8a79600f3dfe, rulings, ui): `just set debt` says what is left to settle.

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
