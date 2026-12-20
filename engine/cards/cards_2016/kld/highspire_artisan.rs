// Generated from the card store by `just card header`: notes go below the end marker.
//! Highspire Artisan {2}{G}
//! Creature — Elf Artificer, 0/3
//!
//! Reach (This creature can block creatures with flying.)
//! Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless
//! Servo artifact creature token.)
// End of the generated card header.
// Phase draft a2b84cecb5f5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::{SERVO, fabricate};

pub static CARD: CardDef = Printed::HighspireArtisan
    .keywords(Keywords::REACH)
    .abilities(&[fabricate(1)])
    .card()
    .creating(&[&SERVO]);
