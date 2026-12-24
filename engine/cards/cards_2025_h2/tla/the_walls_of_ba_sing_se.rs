// Generated from the card store by `just card header`: notes go below the end marker.
//! The Walls of Ba Sing Se {8}
//! Legendary Artifact Creature — Wall, 0/30
//!
//! Defender
//! Other permanents you control have indestructible.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheWallsOfBaSingSe
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::Whose(&Players::You))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
    })])
    .card();
