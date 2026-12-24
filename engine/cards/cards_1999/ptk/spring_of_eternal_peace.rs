// Generated from the card store by `just card header`: notes go below the end marker.
//! Spring of Eternal Peace {3}{G}{G}
//! Sorcery
//!
//! You gain 8 life.
// End of the generated card header.
// Provisional (unread 38ff9c14729c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpringOfEternalPeace
    .abilities(&[Ability::spell().effect(&gain_life(you(), 8))])
    .card();
