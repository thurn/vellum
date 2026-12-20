// Generated from the card store by `just card header`: notes go below the end marker.
//! Amaranthine Wall {4}
//! Artifact Creature — Wall, 0/6
//!
//! Defender
//! {2}: This creature gains indestructible until end of turn. (Damage and effects that say
//! "destroy" don't destroy it.)
// End of the generated card header.
// Phase draft 22b65a6d5df0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmaranthineWall
    .keywords(Keywords::DEFENDER)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
