// Generated from the card store by `just card header`: notes go below the end marker.
//! Patagia Golem {4}
//! Artifact Creature — Golem, 2/3
//!
//! {3}: This creature gains flying until end of turn.
// End of the generated card header.
// Phase draft e71e9621aeb6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatagiaGolem
    .abilities(
        &[Ability::activated(Cost::mana(mana("{3}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
