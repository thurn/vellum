// Generated from the card store by `just card header`: notes go below the end marker.
//! Teeka's Dragon {9}
//! Artifact Creature — Dragon, 5/5
//!
//! Flying; trample; rampage 4 (Whenever this creature becomes blocked, it gets +4/+4 until end of
//! turn for each creature blocking it beyond the first.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeekasDragon
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[Ability::rampage(4)])
    .card();
