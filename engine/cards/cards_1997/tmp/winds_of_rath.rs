// Generated from the card store by `just card header`: notes go below the end marker.
//! Winds of Rath {3}{W}{W}
//! Sorcery
//!
//! Destroy all creatures that aren't enchanted. They can't be regenerated.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WindsOfRath
    .abilities(&[Ability::spell().effect(&destroy_without_regeneration(permanents(
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Enchanted { ours: false }),
        ]),
    )))])
    .card();
