// Generated from the card store by `just card header`: notes go below the end marker.
//! Red Tiger Mechan {3}{R}
//! Artifact Creature — Robot Cat, 3/3
//!
//! Haste
//! Warp {1}{R} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Phase draft 7751b95dd051: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedTigerMechan
    .keywords(Keywords::HASTE)
    .casting(&[CastingOption::warp(mana("{1}{R}"))])
    .card();
