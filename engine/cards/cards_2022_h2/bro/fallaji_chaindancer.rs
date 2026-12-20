// Generated from the card store by `just card header`: notes go below the end marker.
//! Fallaji Chaindancer {3}{R}
//! Creature — Human Soldier, 2/4
//!
//! {2}: This creature gains double strike until end of turn.
// End of the generated card header.
// Phase draft 713091c50dfb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FallajiChaindancer
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
