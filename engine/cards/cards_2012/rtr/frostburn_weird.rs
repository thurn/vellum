// Generated from the card store by `just card header`: notes go below the end marker.
//! Frostburn Weird {U/R}{U/R}
//! Creature — Weird, 1/4
//!
//! {U/R}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 1905f81323f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrostburnWeird
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U/R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
