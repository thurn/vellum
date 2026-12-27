// Generated from the card store by `just card header`: notes go below the end marker.
//! Safe Passage {2}{W}
//! Instant
//!
//! Prevent all damage that would be dealt to you and creatures you control this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SafePassage
    .abilities(&[Ability::spell().effect(&prevent_damage(
        Recipients::Both(Players::You, permanents(creature_you_control())),
        Prevention::All,
        None,
        PreventSide::To,
        false,
    ))])
    .card();
