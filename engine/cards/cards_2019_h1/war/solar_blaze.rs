// Generated from the card store by `just card header`: notes go below the end marker.
//! Solar Blaze {2}{R}{W}
//! Sorcery
//!
//! Each creature deals damage to itself equal to its power.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolarBlaze
    .abilities(&[Ability::spell().effect(&damage_to_themselves(permanents(creature())))])
    .card();
