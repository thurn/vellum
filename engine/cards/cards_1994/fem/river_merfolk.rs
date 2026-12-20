// Generated from the card store by `just card header`: notes go below the end marker.
//! River Merfolk {U}{U}
//! Creature — Merfolk, 2/1
//!
//! {U}: This creature gains mountainwalk until end of turn. (It can't be blocked as long as
//! defending player controls a Mountain.)
// End of the generated card header.
// Phase draft b61503380193: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverMerfolk
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::MOUNTAINWALK)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
