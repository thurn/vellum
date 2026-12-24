// Generated from the card store by `just card header`: notes go below the end marker.
//! Retribution of the Meek {2}{W}
//! Sorcery
//!
//! Destroy all creatures with power 4 or greater. They can't be regenerated.
// End of the generated card header.
// Provisional (unread 3b94ee3c59ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RetributionOfTheMeek
    .abilities(&[
        Ability::spell().effect(&destroy_without_regeneration(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            power_at_least(4),
        ])))),
    ])
    .card();
