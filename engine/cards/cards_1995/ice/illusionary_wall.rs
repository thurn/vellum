// Generated from the card store by `just card header`: notes go below the end marker.
//! Illusionary Wall {4}{U}
//! Creature — Illusion Wall, 7/4
//!
//! Defender, flying, first strike
//! Cumulative upkeep {U} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// End of the generated card header.
// Phase draft f434105311c3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllusionaryWall
    .keywords(
        Keywords::DEFENDER
            .union(Keywords::FIRST_STRIKE)
            .union(Keywords::FLYING),
    )
    .abilities(&[Ability::cumulative_upkeep(Cost::mana(mana("{U}")))])
    .card();
