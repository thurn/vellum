// Generated from the card store by `just card header`: notes go below the end marker.
//! Diregraf Ghoul {B}
//! Creature — Zombie, 2/2
//!
//! This creature enters tapped.
// End of the generated card header.
// Provisional (unread b9da292420aa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiregrafGhoul
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
