// Generated from the card store by `just card header`: notes go below the end marker.
//! Pestilent Kathari {2}{B}
//! Creature — Bird Warrior, 1/1
//!
//! Flying
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! {2}{R}: This creature gains first strike until end of turn.
// End of the generated card header.
// Phase draft 67649690fe83: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PestilentKathari
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
