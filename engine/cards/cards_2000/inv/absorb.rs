// Generated from the card store by `just card header`: notes go below the end marker.
//! Absorb {W}{U}{U}
//! Instant
//!
//! Counter target spell. You gain 3 life.
// End of the generated card header.
// Provisional (unread 0c2840d4b92b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Absorb
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[counter(target()), gain_life(you(), 3)]))])
    .card();
