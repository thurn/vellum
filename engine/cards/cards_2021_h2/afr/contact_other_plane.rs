// Generated from the card store by `just card header`: notes go below the end marker.
//! Contact Other Plane {3}{U}
//! Instant
//!
//! Roll a d20.
//! 1—9 | Draw two cards.
//! 10—19 | Scry 2, then draw two cards.
//! 20 | Scry 3, then draw three cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ContactOtherPlane
    .abilities(&[Ability::spell().effect(&Effect::roll_d(
        20,
        &[
            row(1, 9, &[draw(you(), 2)]),
            row(10, 19, &[scry(you(), 2), draw(you(), 2)]),
            row(20, 20, &[scry(you(), 3), draw(you(), 3)]),
        ],
    ))])
    .card();
