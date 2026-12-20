// Generated from the card store by `just card header`: notes go below the end marker.
//! Igneous Golem {5}
//! Artifact Creature — Golem, 3/4
//!
//! {2}: This creature gains trample until end of turn.
// End of the generated card header.
// Phase draft cc3abb258b95: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IgneousGolem
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
