// Generated from the card store by `just card header`: notes go below the end marker.
//! Bygone Colossus {9}
//! Artifact Creature — Robot Giant, 9/9
//!
//! Warp {3} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Phase draft d4c1c07ecc61: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BygoneColossus
    .casting(&[CastingOption::warp(mana("{3}"))])
    .card();
