// Generated from the card store by `just card header`: notes go below the end marker.
//! Voyage Home {5}{W}{U}
//! Sorcery
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! You draw three cards and gain 3 life.
// End of the generated card header.
// Phase draft 975ddc1b759a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoyageHome
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::spell().effect(&sequence(&[draw(you(), 3), gain_life(you(), 3)])),
    ])
    .card();
