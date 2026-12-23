// Generated from the card store by `just card header`: notes go below the end marker.
//! Dromoka's Gift {4}{G}
//! Instant
//!
//! Bolster 4. (Choose a creature with the least toughness among creatures you control and put four
//! +1/+1 counters on it.)
// End of the generated card header.
// Phase draft 48c2ebb773fe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DromokasGift
    .abilities(&[Ability::spell().effect(&bolster(4))])
    .card();
