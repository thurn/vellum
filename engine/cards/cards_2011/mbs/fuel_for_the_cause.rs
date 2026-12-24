// Generated from the card store by `just card header`: notes go below the end marker.
//! Fuel for the Cause {2}{U}{U}
//! Instant
//!
//! Counter target spell, then proliferate. (Choose any number of permanents and/or players, then
//! give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread dc6918d1beaa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FuelForTheCause
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[counter(target()), Effect::Proliferate]))])
    .card();
