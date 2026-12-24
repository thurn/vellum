// Generated from the card store by `just card header`: notes go below the end marker.
//! Hindering Touch {3}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {2}.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose
//! new targets for the copies.)
// End of the generated card header.
// Provisional (unread e4cc6617ada4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HinderingTouch
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&unless_its_controller_pays(&counter(target()), mana("{2}"))),
        Ability::storm(),
    ])
    .card();
