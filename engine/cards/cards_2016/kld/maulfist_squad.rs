// Generated from the card store by `just card header`: notes go below the end marker.
//! Maulfist Squad {3}{B}
//! Creature — Human Artificer, 3/1
//!
//! Menace
//! Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless
//! Servo artifact creature token.)
// End of the generated card header.
// Phase draft 74ac7ebc419f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::{SERVO, fabricate};

pub static CARD: CardDef = Printed::MaulfistSquad
    .keywords(Keywords::MENACE)
    .abilities(&[fabricate(1)])
    .card()
    .creating(&[&SERVO]);
