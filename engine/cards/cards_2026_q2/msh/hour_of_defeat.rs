// Generated from the card store by `just card header`: notes go below the end marker.
//! Hour of Defeat {3}{B}
//! Instant
//!
//! Destroy target creature. Surveil 1. (Look at the top card of your library. You may put it into
//! your graveyard.)
// End of the generated card header.
// Provisional (unread 87693817435a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HourOfDefeat
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[destroy(target()), surveil(you(), 1)]))])
    .card();
