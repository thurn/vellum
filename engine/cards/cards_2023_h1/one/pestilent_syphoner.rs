// Generated from the card store by `just card header`: notes go below the end marker.
//! Pestilent Syphoner {1}{B}
//! Creature — Phyrexian Insect, 1/1
//!
//! Flying
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// End of the generated card header.
// Provisional (unread 4a166332cb14, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PestilentSyphoner
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::toxic(1)])
    .card();
