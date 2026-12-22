// Generated from the card store by `just card header`: notes go below the end marker.
//! Hammer Dropper {2}{R}{W}
//! Creature — Giant Soldier, 5/2
//!
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
// End of the generated card header.
// Phase draft a20452da5e35: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HammerDropper
    .abilities(&[Ability::mentor()])
    .card();
