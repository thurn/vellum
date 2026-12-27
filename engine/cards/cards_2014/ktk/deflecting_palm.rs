// Generated from the card store by `just card header`: notes go below the end marker.
//! Deflecting Palm {R}{W}
//! Instant
//!
//! The next time a source of your choice would deal damage to you this turn, prevent that damage.
//! If damage is prevented this way, Deflecting Palm deals that much damage to that source's
//! controller.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeflectingPalm
    .abilities(&[Ability::spell().effect(&prevent_next_to_you_and_damage_controller())])
    .card();
