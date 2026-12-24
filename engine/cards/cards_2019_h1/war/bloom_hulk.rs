// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloom Hulk {3}{G}
//! Creature — Plant Elemental, 4/4
//!
//! When this creature enters, proliferate. (Choose any number of permanents and/or players, then
//! give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread f6ea0a74f755, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloomHulk
    .abilities(&[when_enters(&Effect::Proliferate)])
    .card();
