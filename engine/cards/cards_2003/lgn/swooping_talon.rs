// Generated from the card store by `just card header`: notes go below the end marker.
//! Swooping Talon {4}{W}{W}
//! Creature — Bird Soldier, 2/6
//!
//! Flying
//! {1}: This creature loses flying until end of turn.
//! Provoke (Whenever this creature attacks, you may have target creature defending player controls
//! untap and block it if able.)
// End of the generated card header.
// Phase draft 5c7511750610: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwoopingTalon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::LoseKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::PROVOKE,
    ])
    .card();
