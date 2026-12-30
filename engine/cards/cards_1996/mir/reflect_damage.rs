// Generated from the card store by `just card header`: notes go below the end marker.
//! Reflect Damage {3}{R}{W}
//! Instant
//!
//! The next time a source of your choice would deal damage this turn, that damage is dealt to that
//! source's controller instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReflectDamage
    .abilities(&[Ability::spell().effect(&redirect_next_from_chosen_source_to_its_controller())])
    .card();
