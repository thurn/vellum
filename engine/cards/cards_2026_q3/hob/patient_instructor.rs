// Generated from the card store by `just card header`: notes go below the end marker.
//! Patient Instructor {2}{W/U}
//! Creature — Human Citizen, 2/2
//!
//! Vigilance
//! When this creature enters, recruit. (Draw a card, then discard a card. If you discarded a
//! nonland card, create a 1/1 white Human Soldier creature token.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HUMAN_SOLDIER, recruit};

pub static CARD: CardDef = Printed::PatientInstructor
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&recruit())])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
