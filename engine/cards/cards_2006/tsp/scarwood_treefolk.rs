// Generated from the card store by `just card header`: notes go below the end marker.
//! Scarwood Treefolk {3}{G}
//! Creature — Treefolk, 3/5
//!
//! This creature enters tapped.
// End of the generated card header.
// Provisional (unread 9564e8c2ff1f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScarwoodTreefolk
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
