// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruul Nodorog {4}{G}{G}
//! Creature — Beast, 4/4
//!
//! {R}: This creature gains menace until end of turn. (It can't be blocked except by two or more
//! creatures.)
// End of the generated card header.
// Phase draft a5bed7547e38: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GruulNodorog
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
