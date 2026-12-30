// Generated from the card store by `just card header`: notes go below the end marker.
//! Divine Light {W}
//! Sorcery
//!
//! Prevent all damage that would be dealt this turn to creatures you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivineLight
    .abilities(&[Ability::spell().effect(&prevent_all_damage(permanents(creature_you_control())))])
    .card();
