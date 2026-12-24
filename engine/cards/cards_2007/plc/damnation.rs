// Generated from the card store by `just card header`: notes go below the end marker.
//! Damnation {2}{B}{B}
//! Sorcery
//!
//! Destroy all creatures. They can't be regenerated.
// End of the generated card header.
// Provisional (unread ac258ad139d5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Damnation
    .abilities(&[
        Ability::spell().effect(&destroy_without_regeneration(permanents(Filter::Types(
            Types::CREATURE,
        )))),
    ])
    .card();
