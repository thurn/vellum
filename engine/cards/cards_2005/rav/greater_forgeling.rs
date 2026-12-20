// Generated from the card store by `just card header`: notes go below the end marker.
//! Greater Forgeling {3}{R}{R}
//! Creature — Elemental, 3/4
//!
//! {1}{R}: This creature gets +3/-3 until end of turn.
// End of the generated card header.
// Phase draft ba4b86a9604b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
