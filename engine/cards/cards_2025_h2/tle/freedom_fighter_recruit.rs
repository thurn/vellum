// Generated from the card store by `just card header`: notes go below the end marker.
//! Freedom Fighter Recruit {1}{R}
//! Creature — Human Rebel Ally, */2
//!
//! Freedom Fighter Recruit's power is equal to the number of creatures you control.
// End of the generated card header.
// Phase draft 009673241186: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FreedomFighterRecruit
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))))],
    })])
    .card();
