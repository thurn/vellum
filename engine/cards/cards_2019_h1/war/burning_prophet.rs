// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning Prophet {1}{R}
//! Creature — Human Wizard, 1/3
//!
//! Whenever you cast a noncreature spell, this creature gets +1/+0 until end of turn, then scry 1.
// End of the generated card header.
// Provisional (unread 4e5d6e97d7e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningProphet
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 0)], Duration::EndOfTurn),
            scry(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
