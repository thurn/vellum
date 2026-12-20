// Generated from the card store by `just card header`: notes go below the end marker.
//! Nantuko Shade {B}{B}
//! Creature — Insect Shade, 2/1
//!
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 9bb77f1a7737: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NantukoShade
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
