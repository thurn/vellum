// Generated from the card store by `just card header`: notes go below the end marker.
//! Highspire Artisan {2}{G}
//! Creature — Elf Artificer, 0/3
//!
//! Reach (This creature can block creatures with flying.)
//! Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless
//! Servo artifact creature token.)
// End of the generated card header.
// Provisional (unread a2b84cecb5f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{SERVO, fabricate};

pub static CARD: CardDef = Printed::HighspireArtisan
    .keywords(Keywords::REACH)
    .abilities(&[fabricate(1)])
    .card()
    .creating(&[&SERVO]);
