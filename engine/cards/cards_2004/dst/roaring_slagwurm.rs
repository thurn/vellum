// Generated from the card store by `just card header`: notes go below the end marker.
//! Roaring Slagwurm {5}{G}{G}
//! Creature — Wurm, 6/4
//!
//! Whenever this creature attacks, tap all artifacts.
// End of the generated card header.
// Provisional (unread 21ba71f09d3c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoaringSlagwurm
    .abilities(&[whenever_attacks(&Effect::Tap(permanents(Filter::Types(
        Types::ARTIFACT,
    ))))])
    .card();
