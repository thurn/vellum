// Generated from the card store by `just card header`: notes go below the end marker.
//! Necromancer's Assistant {2}{B}
//! Creature — Zombie, 3/1
//!
//! When this creature enters, mill three cards.
// End of the generated card header.
// Provisional (unread 8ae048b93167, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NecromancersAssistant
    .abilities(&[when_enters(&mill(you(), 3))])
    .card();
