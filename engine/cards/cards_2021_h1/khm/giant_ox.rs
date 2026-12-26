// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Ox {1}{W}
//! Creature — Ox, 0/6
//!
//! This creature crews Vehicles using its toughness rather than its power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantOx
    .abilities(&[Ability::rule_change(&crews_with(
        Objects::This,
        CrewPower::ToughnessToCrew,
    ))])
    .card();
