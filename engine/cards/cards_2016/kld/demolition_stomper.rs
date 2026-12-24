// Generated from the card store by `just card header`: notes go below the end marker.
//! Demolition Stomper {6}
//! Artifact — Vehicle, 10/7
//!
//! This Vehicle can't be blocked by creatures with power 2 or less.
//! Crew 5 (Tap any number of creatures you control with total power 5 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread c6bb4ab27d4f, rulings, ui): `just set debt` says what is left to settle.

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
