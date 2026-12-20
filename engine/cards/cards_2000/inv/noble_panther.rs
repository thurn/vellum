// Generated from the card store by `just card header`: notes go below the end marker.
//! Noble Panther {1}{G}{W}
//! Creature — Cat, 3/3
//!
//! {1}: This creature gains first strike until end of turn.
// End of the generated card header.
// Phase draft 94b95d4f59d4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoblePanther
    .abilities(
        &[Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
