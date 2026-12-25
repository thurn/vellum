// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought Harvester {3}{U}
//! Creature — Eldrazi Drone, 2/4
//!
//! Devoid (This card has no color.)
//! Flying
//! Whenever you cast a colorless spell, target opponent exiles the top card of their library.
// End of the generated card header.
// Provisional (unread 4c21418807d4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtHarvester
    .keywords(Keywords::DEVOID.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colorless))
            .target(&TargetSpec::opponent())
            .effect(&exile(top_of_library(&target_player(), 1))),
    ])
    .card();
