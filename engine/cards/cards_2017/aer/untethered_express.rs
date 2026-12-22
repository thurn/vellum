// Generated from the card store by `just card header`: notes go below the end marker.
//! Untethered Express {4}
//! Artifact — Vehicle, 4/4
//!
//! Trample
//! Whenever this Vehicle attacks, put a +1/+1 counter on it.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 554b86b3c210: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UntetheredExpress
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        whenever_attacks(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::crew(1),
    ])
    .card();
