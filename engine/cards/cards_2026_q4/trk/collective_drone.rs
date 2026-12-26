// Generated from the card store by `just card header`: notes go below the end marker.
//! Collective Drone {1}{B}
//! Artifact Creature — Borg, */2
//!
//! Collective Drone's power is equal to the number of artifact creatures you control.
// End of the generated card header.
// Provisional (unread 2af2c7c18b7e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CollectiveDrone
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))))],
    })])
    .card();
