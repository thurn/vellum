// Generated from the card store by `just card header`: notes go below the end marker.
//! Blade Instructor {2}{W}
//! Creature — Human Soldier, 3/1
//!
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
// End of the generated card header.
// Phase draft 37aa8d859d7e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladeInstructor
    .abilities(&[Ability::mentor()])
    .card();
