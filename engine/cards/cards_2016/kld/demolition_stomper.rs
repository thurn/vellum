// Generated from the card store by `just card header`: notes go below the end marker.
//! Demolition Stomper {6}
//! Artifact — Vehicle, 10/7
//!
//! This Vehicle can't be blocked by creatures with power 2 or less.
//! Crew 5 (Tap any number of creatures you control with total power 5 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft c6bb4ab27d4f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemolitionStomper
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
        Ability::crew(5),
    ])
    .card();
