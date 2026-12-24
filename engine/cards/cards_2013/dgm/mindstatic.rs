// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindstatic {3}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {6}.
// End of the generated card header.
// Provisional (unread ac9281a3a1f6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mindstatic
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{6}")))])
    .card();
