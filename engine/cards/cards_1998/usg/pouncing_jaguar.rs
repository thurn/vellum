// Generated from the card store by `just card header`: notes go below the end marker.
//! Pouncing Jaguar {G}
//! Creature — Cat, 2/2
//!
//! Echo {G} (At the beginning of your upkeep, if this came under your control since the beginning
//! of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Phase draft 754fafaee417: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PouncingJaguar
    .abilities(&[Ability::echo(mana("{G}"))])
    .card();
