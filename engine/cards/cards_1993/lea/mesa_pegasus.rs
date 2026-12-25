// Generated from the card store by `just card header`: notes go below the end marker.
//! Mesa Pegasus {1}{W}
//! Creature — Pegasus, 1/1
//!
//! Flying; banding (Any creatures with banding, and up to one without, can attack in a band. Bands
//! are blocked as a group. If any creatures with banding you control are blocking or being blocked
//! by a creature, you divide that creature's combat damage, not its controller, among any of the
//! creatures it's being blocked by or is blocking.)
// End of the generated card header.
// Provisional (unread 7440b664ca81, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MesaPegasus
    .keywords(Keywords::BANDING.union(Keywords::FLYING))
    .card();
