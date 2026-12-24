// Generated from the card store by `just card header`: notes go below the end marker.
//! Convolute {2}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {4}.
// End of the generated card header.
// Provisional (unread ad5b4a7c486d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Convolute
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{4}")))])
    .card();
