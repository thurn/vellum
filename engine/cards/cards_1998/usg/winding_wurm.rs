// Generated from the card store by `just card header`: notes go below the end marker.
//! Winding Wurm {4}{G}
//! Creature — Wurm, 6/6
//!
//! Echo {4}{G} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Provisional (unread 041b6156029e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WindingWurm
    .abilities(&[Ability::echo(mana("{4}{G}"))])
    .card();
