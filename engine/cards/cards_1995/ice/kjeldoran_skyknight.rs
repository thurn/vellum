// Generated from the card store by `just card header`: notes go below the end marker.
//! Kjeldoran Skyknight {2}{W}
//! Creature — Human Knight, 1/1
//!
//! Flying; first strike; banding (Any creatures with banding, and up to one without, can attack in
//! a band. Bands are blocked as a group. If any creatures with banding you control are blocking or
//! being blocked by a creature, you divide that creature's combat damage, not its controller, among
//! any of the creatures it's being blocked by or is blocking.)
// End of the generated card header.
// Provisional (unread c6aef77fca51, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KjeldoranSkyknight
    .keywords(
        Keywords::BANDING
            .union(Keywords::FIRST_STRIKE)
            .union(Keywords::FLYING),
    )
    .card();
