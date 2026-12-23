// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughtcast {4}{U}
//! Sorcery
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Draw two cards.
// End of the generated card header.
// Phase draft 2c29ddd918db: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thoughtcast
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::spell().effect(&draw(you(), 2)),
    ])
    .card();
