// Generated from the card store by `just card header`: notes go below the end marker.
//! Shivan Raptor {2}{R}
//! Creature — Dinosaur, 3/1
//!
//! First strike, haste
//! Echo {2}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Provisional (unread 8460b5675269, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShivanRaptor
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
    .abilities(&[Ability::echo(mana("{2}{R}"))])
    .card();
