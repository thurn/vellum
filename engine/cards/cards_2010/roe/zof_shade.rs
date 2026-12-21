// Generated from the card store by `just card header`: notes go below the end marker.
//! Zof Shade {3}{B}
//! Creature — Shade, 2/2
//!
//! {2}{B}: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft cf563bf17afc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZofShade
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
