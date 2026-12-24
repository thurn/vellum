// Generated from the card store by `just card header`: notes go below the end marker.
//! Dromoka's Gift {4}{G}
//! Instant
//!
//! Bolster 4. (Choose a creature with the least toughness among creatures you control and put four
//! +1/+1 counters on it.)
// End of the generated card header.
// Provisional (unread 48c2ebb773fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DromokasGift
    .abilities(&[Ability::spell().effect(&bolster(4))])
    .card();
