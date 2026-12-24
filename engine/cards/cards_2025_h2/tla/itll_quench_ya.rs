// Generated from the card store by `just card header`: notes go below the end marker.
//! It'll Quench Ya! {1}{U}
//! Instant — Lesson
//!
//! Counter target spell unless its controller pays {2}.
// End of the generated card header.
// Provisional (unread 333dcc291753, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ItllQuenchYa
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{2}")))])
    .card();
