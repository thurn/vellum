// Generated from the card store by `just card header`: notes go below the end marker.
//! Calciderm {2}{W}{W}
//! Creature — Beast, 5/5
//!
//! Shroud (This creature can't be the target of spells or abilities.)
//! Vanishing 4 (This creature enters with four time counters on it. At the beginning of your
//! upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
// End of the generated card header.
// Phase draft a9e59f67b0e1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Calciderm
    .keywords(Keywords::SHROUD)
    .abilities(&[
        Ability::vanishing(4),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
    ])
    .card();
