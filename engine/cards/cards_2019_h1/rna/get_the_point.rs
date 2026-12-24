// Generated from the card store by `just card header`: notes go below the end marker.
//! Get the Point {3}{B}{R}
//! Instant
//!
//! Destroy target creature. Scry 1.
// End of the generated card header.
// Provisional (unread 1dfcdbfb88cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GetThePoint
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[destroy(target()), scry(you(), 1)]))])
    .card();
