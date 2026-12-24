// Generated from the card store by `just card header`: notes go below the end marker.
//! Weaponcraft Enthusiast {2}{B}
//! Creature — Aetherborn Artificer, 0/1
//!
//! Fabricate 2 (When this creature enters, put two +1/+1 counters on it or create two 1/1 colorless
//! Servo artifact creature tokens.)
// End of the generated card header.
// Provisional (unread 03b3c034bd02, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{SERVO, fabricate};

pub static CARD: CardDef = Printed::WeaponcraftEnthusiast
    .abilities(&[fabricate(2)])
    .card()
    .creating(&[&SERVO]);
