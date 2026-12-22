// Generated from the card store by `just card header`: notes go below the end marker.
//! Elegant Edgecrafters {4}{G}{G}
//! Creature — Elf Artificer, 3/4
//!
//! This creature can't be blocked by creatures with power 2 or less.
//! Fabricate 2 (When this creature enters, put two +1/+1 counters on it or create two 1/1 colorless
//! Servo artifact creature tokens.)
// End of the generated card header.
// Phase draft b52ec87a8225: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::{SERVO, fabricate};

pub static CARD: CardDef = Printed::ElegantEdgecrafters
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
        fabricate(2),
    ])
    .card()
    .creating(&[&SERVO]);
