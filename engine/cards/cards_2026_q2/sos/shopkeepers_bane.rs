// Generated from the card store by `just card header`: notes go below the end marker.
//! Shopkeeper's Bane {2}{G}
//! Creature — Badger Pest, 4/2
//!
//! Trample
//! Whenever this creature attacks, you gain 2 life.
// End of the generated card header.
// Provisional (unread b81de5408edc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShopkeepersBane
    .keywords(Keywords::TRAMPLE)
    .abilities(&[whenever_attacks(&gain_life(you(), 2))])
    .card();
