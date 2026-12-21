// Generated from the card store by `just card header`: notes go below the end marker.
//! Zendikar Incarnate {2}{R}{G}
//! Creature — Elemental, */4
//!
//! Zendikar Incarnate's power is equal to the number of lands you control.
// End of the generated card header.
// Phase draft 4a2493d32e6f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZendikarIncarnate
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))))],
    })])
    .card();
