// Generated from the card store by `just card header`: notes go below the end marker.
//! Countermand {2}{U}{U}
//! Instant
//!
//! Counter target spell. Its controller mills four cards.
// End of the generated card header.
// Provisional (unread 23a69a32520a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Countermand
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            mill(controller_of(target()), 4),
        ]))])
    .card();
