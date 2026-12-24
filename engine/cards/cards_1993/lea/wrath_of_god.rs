// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrath of God {2}{W}{W}
//! Sorcery
//!
//! Destroy all creatures. They can't be regenerated.
// End of the generated card header.
// Provisional (unread b7c2fb75fa50, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WrathOfGod
    .abilities(&[
        Ability::spell().effect(&destroy_without_regeneration(permanents(Filter::Types(
            Types::CREATURE,
        )))),
    ])
    .card();
