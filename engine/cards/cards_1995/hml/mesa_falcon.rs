// Generated from the card store by `just card header`: notes go below the end marker.
//! Mesa Falcon {1}{W}
//! Creature — Bird, 1/1
//!
//! Flying
//! {1}{W}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 8a9542092b90, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MesaFalcon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
