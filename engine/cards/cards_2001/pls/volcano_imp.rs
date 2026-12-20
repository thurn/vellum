// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcano Imp {3}{B}
//! Creature — Imp, 2/2
//!
//! Flying
//! {1}{R}: This creature gains first strike until end of turn.
// End of the generated card header.
// Phase draft 5a3c35ac34b1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolcanoImp
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
