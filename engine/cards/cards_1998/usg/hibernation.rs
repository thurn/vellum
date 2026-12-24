// Generated from the card store by `just card header`: notes go below the end marker.
//! Hibernation {2}{U}
//! Instant
//!
//! Return all green permanents to their owners' hands.
// End of the generated card header.
// Provisional (unread fa2abd5f1f58, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hibernation
    .abilities(&[
        Ability::spell().effect(&return_to_hand(permanents(Filter::Colors(Colors::GREEN))))
    ])
    .card();
