// Generated from the card store by `just card header`: notes go below the end marker.
//! Greater Forgeling {3}{R}{R}
//! Creature — Elemental, 3/4
//!
//! {1}{R}: This creature gets +3/-3 until end of turn.
// End of the generated card header.
// Provisional (unread ba4b86a9604b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreaterForgeling
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(3, -3)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
