// Generated from the card store by `just card header`: notes go below the end marker.
//! Flamecore Elemental {2}{R}{R}
//! Creature — Elemental, 5/4
//!
//! Echo {2}{R}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Provisional (unread 451b77e4af74, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlamecoreElemental
    .abilities(&[Ability::echo(mana("{2}{R}{R}"))])
    .card();
