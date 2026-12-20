// Generated from the card store by `just card header`: notes go below the end marker.
//! Roofstalker Wight {1}{B}
//! Creature — Zombie, 2/1
//!
//! {1}{U}: This creature gains flying until end of turn.
// End of the generated card header.
// Phase draft 4441b547bcd4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoofstalkerWight
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
