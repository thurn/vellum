// Generated from the card store by `just card header`: notes go below the end marker.
//! Illusionary Wall {4}{U}
//! Creature — Illusion Wall, 7/4
//!
//! Defender, flying, first strike
//! Cumulative upkeep {U} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// End of the generated card header.
// Provisional (unread f434105311c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllusionaryWall
    .keywords(
        Keywords::DEFENDER
            .union(Keywords::FIRST_STRIKE)
            .union(Keywords::FLYING),
    )
    .abilities(&[Ability::cumulative_upkeep(Cost::mana(mana("{U}")))])
    .card();
