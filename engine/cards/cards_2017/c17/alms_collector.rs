// Generated from the card store by `just card header`: notes go below the end marker.
//! Alms Collector {3}{W}
//! Creature — Cat Cleric, 3/4
//!
//! Flash
//! If an opponent would draw two or more cards, instead you and that player each draw a card.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlmsCollector
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::replacing(&Replacement::splits_opponent_draws())])
    .card();
