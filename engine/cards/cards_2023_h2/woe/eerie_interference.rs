// Generated from the card store by `just card header`: notes go below the end marker.
//! Eerie Interference {2}{W}
//! Instant
//!
//! Prevent all damage that would be dealt to you and creatures you control this turn by creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EerieInterference
    .abilities(&[Ability::spell().effect(&prevent_all_damage_by(
        permanents(creature_you_control()),
        &creature(),
    ))])
    .card();
