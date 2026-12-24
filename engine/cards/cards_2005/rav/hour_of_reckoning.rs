// Generated from the card store by `just card header`: notes go below the end marker.
//! Hour of Reckoning {4}{W}{W}{W}
//! Sorcery
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Destroy all nontoken creatures.
// End of the generated card header.
// Provisional (unread 582d2343d460, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HourOfReckoning
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
    ]))))])
    .card();
