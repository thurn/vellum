// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulsurge Elemental {3}{R}
//! Creature — Elemental, */1
//!
//! First strike
//! Soulsurge Elemental's power is equal to the number of creatures you control.
// End of the generated card header.
// Phase draft aa454ff2d66b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulsurgeElemental
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))))],
    })])
    .card();
