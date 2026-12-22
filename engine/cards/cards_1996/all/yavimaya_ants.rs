// Generated from the card store by `just card header`: notes go below the end marker.
//! Yavimaya Ants {2}{G}{G}
//! Creature — Insect, 5/1
//!
//! Trample, haste
//! Cumulative upkeep {G}{G} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// End of the generated card header.
// Phase draft f3b7465f02c3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YavimayaAnts
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[Ability::cumulative_upkeep(Cost::mana(mana("{G}{G}")))])
    .card();
