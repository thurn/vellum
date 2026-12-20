// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Aesthir {2}{W}
//! Creature — Bird, 1/1
//!
//! Flying, first strike
//! {W}{W}: This creature gets +2/+0 until end of turn. Activate only once each turn.
// End of the generated card header.
// Phase draft 5c41c61ee43a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildAesthir
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
    .abilities(&[Ability::activated(Cost::mana(mana("{W}{W}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
