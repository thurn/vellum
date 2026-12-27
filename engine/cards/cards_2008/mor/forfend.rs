// Generated from the card store by `just card header`: notes go below the end marker.
//! Forfend {1}{W}
//! Instant
//!
//! Prevent all damage that would be dealt to creatures this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Forfend
    .abilities(&[Ability::spell().effect(&prevent_all_damage(permanents(creature())))])
    .card();
