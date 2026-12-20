// Generated from the card store by `just card header`: notes go below the end marker.
//! Dukhara Peafowl {4}
//! Artifact Creature — Bird, 2/4
//!
//! {U}: This creature gains flying until end of turn.
// End of the generated card header.
// Phase draft d4497c725746: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DukharaPeafowl
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
