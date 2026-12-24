// Generated from the card store by `just card header`: notes go below the end marker.
//! Red Tiger Mechan {3}{R}
//! Artifact Creature — Robot Cat, 3/3
//!
//! Haste
//! Warp {1}{R} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (unread 7751b95dd051, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedTigerMechan
    .keywords(Keywords::HASTE)
    .casting(&[CastingOption::warp(mana("{1}{R}"))])
    .card();
