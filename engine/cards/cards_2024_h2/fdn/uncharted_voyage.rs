// Generated from the card store by `just card header`: notes go below the end marker.
//! Uncharted Voyage {3}{U}
//! Instant
//!
//! Target creature's owner puts it on their choice of the top or bottom of their library.
//! Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnchartedVoyage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature()))
        .effect(&sequence(&[
            put_into_library(target(), LibraryPosition::TopOrBottom),
            surveil(you(), 1),
        ]))])
    .card();
