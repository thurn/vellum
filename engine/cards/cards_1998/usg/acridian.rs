// Generated from the card store by `just card header`: notes go below the end marker.
//! Acridian {1}{G}
//! Creature — Insect, 2/4
//!
//! Echo {1}{G} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Provisional (unread d2f1cff16d11, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Acridian
    .abilities(&[Ability::echo(mana("{1}{G}"))])
    .card();
