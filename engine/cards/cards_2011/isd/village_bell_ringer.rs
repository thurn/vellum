// Generated from the card store by `just card header`: notes go below the end marker.
//! Village Bell-Ringer {2}{W}
//! Creature — Human Scout, 1/4
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, untap all creatures you control.
// End of the generated card header.
// Provisional (unread e213a8f13ebb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VillageBellRinger
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&Effect::Untap(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ]))))])
    .card();
