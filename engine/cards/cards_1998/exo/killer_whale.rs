// Generated from the card store by `just card header`: notes go below the end marker.
//! Killer Whale {3}{U}{U}
//! Creature — Whale, 3/5
//!
//! {U}: This creature gains flying until end of turn.
// End of the generated card header.
// Phase draft b7c25a73e1ce: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KillerWhale
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
