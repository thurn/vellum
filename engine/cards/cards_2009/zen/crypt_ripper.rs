// Generated from the card store by `just card header`: notes go below the end marker.
//! Crypt Ripper {2}{B}{B}
//! Creature — Shade, 2/2
//!
//! Haste
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 109dee5f100f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CryptRipper
    .keywords(Keywords::HASTE)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
