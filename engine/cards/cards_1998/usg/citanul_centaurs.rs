// Generated from the card store by `just card header`: notes go below the end marker.
//! Citanul Centaurs {3}{G}
//! Creature — Centaur, 6/3
//!
//! Shroud (This creature can't be the target of spells or abilities.)
//! Echo {3}{G} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Provisional (unread 6ae3cb28069a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CitanulCentaurs
    .keywords(Keywords::SHROUD)
    .abilities(&[Ability::echo(mana("{3}{G}"))])
    .card();
