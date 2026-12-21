// Generated from the card store by `just card header`: notes go below the end marker.
//! Visionary Augmenter {2}{W}{W}
//! Creature — Dwarf Artificer, 2/1
//!
//! Fabricate 2 (When this creature enters, put two +1/+1 counters on it or create two 1/1 colorless
//! Servo artifact creature tokens.)
// End of the generated card header.
// Phase draft a6ede1fd053d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::{SERVO, fabricate};

pub static CARD: CardDef = Printed::VisionaryAugmenter
    .abilities(&[fabricate(2)])
    .card()
    .creating(&[&SERVO]);
