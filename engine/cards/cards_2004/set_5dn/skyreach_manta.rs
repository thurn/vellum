// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyreach Manta {5}
//! Artifact Creature — Fish, 0/0
//!
//! Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast
//! it.)
//! Flying
// End of the generated card header.
// Provisional (unread 37f2b9cfa3ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyreachManta
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::sunburst()])
    .card();
