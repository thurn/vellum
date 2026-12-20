// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightwing Shade {4}{B}
//! Creature — Shade, 2/2
//!
//! Flying
//! {1}{B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 2200136815e0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightwingShade
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
