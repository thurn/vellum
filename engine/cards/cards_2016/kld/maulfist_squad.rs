// Generated from the card store by `just card header`: notes go below the end marker.
//! Maulfist Squad {3}{B}
//! Creature — Human Artificer, 3/1
//!
//! Menace
//! Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless
//! Servo artifact creature token.)
// End of the generated card header.
// Provisional (unread 74ac7ebc419f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{SERVO, fabricate};

pub static CARD: CardDef = Printed::MaulfistSquad
    .keywords(Keywords::MENACE)
    .abilities(&[fabricate(1)])
    .card()
    .creating(&[&SERVO]);
