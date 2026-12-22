// Generated from the card store by `just card header`: notes go below the end marker.
//! Runeboggle {2}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {1}.
//! Draw a card.
// End of the generated card header.
// Phase draft b817b0ee8973: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Runeboggle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            unless_its_controller_pays(&counter(target()), mana("{1}")),
            draw(you(), 1),
        ]))])
    .card();
