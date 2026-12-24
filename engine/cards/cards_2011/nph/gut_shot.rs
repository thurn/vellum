// Generated from the card store by `just card header`: notes go below the end marker.
//! Gut Shot {R/P}
//! Instant
//!
//! ({R/P} can be paid with either {R} or 2 life.)
//! Gut Shot deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 5ea73996311e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GutShot
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
