// Generated from the card store by `just card header`: notes go below the end marker.
//! Moorland Inquisitor {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! {2}{W}: This creature gains first strike until end of turn. (It deals combat damage before
//! creatures without first strike.)
// End of the generated card header.
// Phase draft 2413366bcf85: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoorlandInquisitor
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
