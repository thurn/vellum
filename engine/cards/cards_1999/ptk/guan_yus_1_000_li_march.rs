// Generated from the card store by `just card header`: notes go below the end marker.
//! Guan Yu's 1,000-Li March {4}{W}{W}
//! Sorcery
//!
//! Destroy all tapped creatures.
// End of the generated card header.
// Provisional (unread 5b696863bba3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuanYus1000LiMarch
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Tapped,
    ]))))])
    .card();
