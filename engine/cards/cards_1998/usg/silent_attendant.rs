// Generated from the card store by `just card header`: notes go below the end marker.
//! Silent Attendant {2}{W}
//! Creature — Human Cleric, 0/2
//!
//! {T}: You gain 1 life.
// End of the generated card header.
// Phase draft 4669e6b41f94: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilentAttendant
    .abilities(&[Ability::activated(Cost::TAP).effect(&gain_life(you(), 1))])
    .card();
