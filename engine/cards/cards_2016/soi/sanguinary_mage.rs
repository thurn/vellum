// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanguinary Mage {1}{R}
//! Creature — Vampire Wizard, 1/3
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (unread f96214a68f4e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanguinaryMage
    .abilities(&[Ability::prowess()])
    .card();
