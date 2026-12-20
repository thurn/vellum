// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambitious Aetherborn {4}{B}
//! Creature — Aetherborn Artificer, 4/3
//!
//! Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless
//! Servo artifact creature token.)
// End of the generated card header.
// Phase draft 2b2a8adcae30: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::{SERVO, fabricate};

pub static CARD: CardDef = Printed::AmbitiousAetherborn
    .abilities(&[fabricate(1)])
    .card()
    .creating(&[&SERVO]);
