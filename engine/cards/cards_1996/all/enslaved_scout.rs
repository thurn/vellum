// Generated from the card store by `just card header`: notes go below the end marker.
//! Enslaved Scout {2}{R}
//! Creature — Goblin Scout, 2/2
//!
//! {2}: This creature gains mountainwalk until end of turn. (It can't be blocked as long as
//! defending player controls a Mountain.)
// End of the generated card header.
// Phase draft 79277c7a3ad8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnslavedScout
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::MOUNTAINWALK)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
