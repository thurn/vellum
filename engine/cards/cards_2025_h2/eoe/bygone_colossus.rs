// Generated from the card store by `just card header`: notes go below the end marker.
//! Bygone Colossus {9}
//! Artifact Creature — Robot Giant, 9/9
//!
//! Warp {3} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (unread d4c1c07ecc61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BygoneColossus
    .casting(&[CastingOption::warp(mana("{3}"))])
    .card();
