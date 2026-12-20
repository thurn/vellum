// Generated from the card store by `just card header`: notes go below the end marker.
//! Hooded Kavu {2}{R}
//! Creature — Kavu, 2/2
//!
//! {B}: This creature gains fear until end of turn. (It can't be blocked except by artifact
//! creatures and/or black creatures.)
// End of the generated card header.
// Phase draft 93ea24ce4f5e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoodedKavu
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FEAR)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
