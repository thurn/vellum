// Generated from the card store by `just card header`: notes go below the end marker.
//! Shimmerscale Drake {4}{U}
//! Creature — Drake, 3/4
//!
//! Flying
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 329aa9d7ce97, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShimmerscaleDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
