// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciple of the Old Ways {1}{G}
//! Creature — Human Warrior, 2/2
//!
//! {R}: This creature gains first strike until end of turn.
// End of the generated card header.
// Phase draft 6530d15b9e03: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiscipleOfTheOldWays
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
