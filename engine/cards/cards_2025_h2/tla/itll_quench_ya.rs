// Generated from the card store by `just card header`: notes go below the end marker.
//! It'll Quench Ya! {1}{U}
//! Instant — Lesson
//!
//! Counter target spell unless its controller pays {2}.
// End of the generated card header.
// Phase draft 333dcc291753: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ItllQuenchYa
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{2}")))])
    .card();
