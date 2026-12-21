// Generated from the card store by `just card header`: notes go below the end marker.
//! Swarm of Rats {1}{B}
//! Creature — Rat, */1
//!
//! Swarm of Rats's power is equal to the number of Rats you control.
// End of the generated card header.
// Phase draft 3f939107ff3d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwarmOfRats
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Rat),
            Filter::Whose(&Players::You),
        ]))))],
    })])
    .card();
