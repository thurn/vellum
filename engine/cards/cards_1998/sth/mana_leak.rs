// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Leak {1}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {3}.
// End of the generated card header.
// Provisional (unread e1e15e60667a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaLeak
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{3}")))])
    .card();
