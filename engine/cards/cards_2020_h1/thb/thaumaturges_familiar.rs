// Generated from the card store by `just card header`: notes go below the end marker.
//! Thaumaturge's Familiar {3}
//! Artifact Creature — Bird, 1/3
//!
//! Flying
//! When this creature enters, scry 1.
// End of the generated card header.
// Provisional (unread 6f858e6eb207, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThaumaturgesFamiliar
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&scry(you(), 1))])
    .card();
