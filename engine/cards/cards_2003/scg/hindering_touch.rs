// Generated from the card store by `just card header`: notes go below the end marker.
//! Hindering Touch {3}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {2}.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose
//! new targets for the copies.)
// End of the generated card header.
// Phase draft e4cc6617ada4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HinderingTouch
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&unless_its_controller_pays(&counter(target()), mana("{2}"))),
        Ability::storm(),
    ])
    .card();
