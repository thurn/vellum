// Generated from the card store by `just card header`: notes go below the end marker.
//! Pouncing Jaguar {G}
//! Creature — Cat, 2/2
//!
//! Echo {G} (At the beginning of your upkeep, if this came under your control since the beginning
//! of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Provisional (unread 754fafaee417, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PouncingJaguar
    .abilities(&[Ability::echo(mana("{G}"))])
    .card();
