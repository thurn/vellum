// Generated from the card store by `just card header`: notes go below the end marker.
//! Stymied Hopes {1}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {1}. Scry 1. (Look at the top card of your
//! library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 16e840612444, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StymiedHopes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            unless_its_controller_pays(&counter(target()), mana("{1}")),
            scry(you(), 1),
        ]))])
    .card();
