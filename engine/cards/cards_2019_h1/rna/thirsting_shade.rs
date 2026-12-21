// Generated from the card store by `just card header`: notes go below the end marker.
//! Thirsting Shade {B}
//! Creature — Shade, 1/1
//!
//! Lifelink
//! {2}{B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 5ac4b987c71e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThirstingShade
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
