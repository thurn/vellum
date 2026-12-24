// Generated from the card store by `just card header`: notes go below the end marker.
//! Kingpin's Pet {1}{W}{B}
//! Creature — Thrull, 2/2
//!
//! Flying
//! Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and
//! you gain that much life.)
// End of the generated card header.
// Provisional (unread f704f0d06e3e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KingpinsPet
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::EXTORT])
    .card();
