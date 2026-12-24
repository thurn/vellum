// Generated from the card store by `just card header`: notes go below the end marker.
//! Citywide Bust {1}{W}{W}
//! Sorcery
//!
//! Destroy all creatures with toughness 4 or greater.
// End of the generated card header.
// Provisional (unread bfbd19bc28c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CitywideBust
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        toughness_at_least(4),
    ]))))])
    .card();
