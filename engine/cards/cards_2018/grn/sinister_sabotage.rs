// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinister Sabotage {1}{U}{U}
//! Instant
//!
//! Counter target spell.
//! Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 54f6afe51af8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SinisterSabotage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[counter(target()), surveil(you(), 1)]))])
    .card();
