// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Crab {4}{U}
//! Creature — Crab, 3/3
//!
//! {U}: This creature gains shroud until end of turn. (It can't be the target of spells or
//! abilities.)
// End of the generated card header.
// Phase draft 744f928b0c3f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantCrab
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::SHROUD)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
