// Generated from the card store by `just card header`: notes go below the end marker.
//! Perilous Shadow {2}{B}{B}
//! Creature — Insect Shade, 0/4
//!
//! {1}{B}: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 847ce6b425c8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerilousShadow
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
