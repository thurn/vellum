// Generated from the card store by `just card header`: notes go below the end marker.
//! Eye for an Eye {W}{W}
//! Instant
//!
//! The next time a source of your choice would deal damage to you this turn, instead that source
//! deals that much damage to you and Eye for an Eye deals that much damage to that source's
//! controller.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyeForAnEye
    .abilities(&[Ability::spell().effect(&next_damage_to_you_also_to_its_controller())])
    .card();
