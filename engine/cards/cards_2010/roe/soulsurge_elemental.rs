// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulsurge Elemental {3}{R}
//! Creature — Elemental, */1
//!
//! First strike
//! Soulsurge Elemental's power is equal to the number of creatures you control.
// End of the generated card header.
// Provisional (unread aa454ff2d66b, rulings, ui): `just set debt` says what is left to settle.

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
