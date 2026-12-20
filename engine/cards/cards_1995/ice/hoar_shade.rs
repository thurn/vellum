// Generated from the card store by `just card header`: notes go below the end marker.
//! Hoar Shade {3}{B}
//! Creature — Shade, 1/2
//!
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 1e5f7a01fab9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoarShade
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
