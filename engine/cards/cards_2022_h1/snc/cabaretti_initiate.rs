// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabaretti Initiate {G}
//! Creature — Raccoon Citizen, 1/2
//!
//! {2}{R/W}: This creature gains double strike until end of turn.
// End of the generated card header.
// Phase draft 470c157006c6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CabarettiInitiate
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R/W}{2}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
