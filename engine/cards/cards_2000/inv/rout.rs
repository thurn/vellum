// Generated from the card store by `just card header`: notes go below the end marker.
//! Rout {3}{W}{W}
//! Sorcery
//!
//! You may cast this spell as though it had flash if you pay {2} more to cast it. (You may cast it
//! any time you could cast an instant.)
//! Destroy all creatures. They can't be regenerated.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rout
    .casting(&[CastingOption::AdditionalForFlash {
        cost: mana("{2}"),
        parts: &[],
    }])
    .abilities(&[
        Ability::spell().effect(&destroy_without_regeneration(permanents(Filter::Types(
            Types::CREATURE,
        )))),
    ])
    .card();
