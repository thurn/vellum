// Generated from the card store by `just card header`: notes go below the end marker.
//! Get the Point {3}{B}{R}
//! Instant
//!
//! Destroy target creature. Scry 1.
// End of the generated card header.
// Phase draft 1dfcdbfb88cf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GetThePoint
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[destroy(target()), scry(you(), 1)]))])
    .card();
