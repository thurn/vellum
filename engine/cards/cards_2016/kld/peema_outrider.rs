// Generated from the card store by `just card header`: notes go below the end marker.
//! Peema Outrider {2}{G}{G}
//! Creature — Elf Artificer, 3/3
//!
//! Trample
//! Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless
//! Servo artifact creature token.)
// End of the generated card header.
// Provisional (unread 81f53836cb37, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{SERVO, fabricate};

pub static CARD: CardDef = Printed::PeemaOutrider
    .keywords(Keywords::TRAMPLE)
    .abilities(&[fabricate(1)])
    .card()
    .creating(&[&SERVO]);
