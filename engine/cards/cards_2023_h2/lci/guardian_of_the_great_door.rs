// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian of the Great Door {W}{W}
//! Creature — Angel, 4/4
//!
//! As an additional cost to cast this spell, tap four untapped artifacts, creatures, and/or lands
//! you control.
//! Flying
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardianOfTheGreatDoor
    .keywords(Keywords::FLYING)
    .additional_cost(&[CostPart::tap_n(
        Filter::Types(Types::ARTIFACT.union(Types::CREATURE).union(Types::LAND)),
        4,
    )])
    .card();
