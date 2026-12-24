// Generated from the card store by `just card header`: notes go below the end marker.
//! Glint-Sleeve Artisan {2}{W}
//! Creature — Dwarf Artificer, 2/2
//!
//! Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless
//! Servo artifact creature token.)
// End of the generated card header.
// Provisional (unread 4576f8962c04, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{SERVO, fabricate};

pub static CARD: CardDef = Printed::GlintSleeveArtisan
    .abilities(&[fabricate(1)])
    .card()
    .creating(&[&SERVO]);
