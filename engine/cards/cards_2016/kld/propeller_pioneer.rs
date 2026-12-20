// Generated from the card store by `just card header`: notes go below the end marker.
//! Propeller Pioneer {3}{W}
//! Creature — Human Artificer, 2/1
//!
//! Flying
//! Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless
//! Servo artifact creature token.)
// End of the generated card header.
// Phase draft e5d86fc1cd41: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::{SERVO, fabricate};

pub static CARD: CardDef = Printed::PropellerPioneer
    .keywords(Keywords::FLYING)
    .abilities(&[fabricate(1)])
    .card()
    .creating(&[&SERVO]);
