// Generated from the card store by `just card header`: notes go below the end marker.
//! Hotshot Mechanic {W}
//! Artifact Creature — Fox Pilot, 2/1
//!
//! This creature crews Vehicles as though its power were 2 greater.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HotshotMechanic
    .abilities(&[Ability::rule_change(&crews_with(
        Objects::This,
        CrewPower::PlusToCrew(2),
    ))])
    .card();
