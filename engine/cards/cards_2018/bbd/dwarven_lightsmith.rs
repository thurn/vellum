// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Lightsmith {5}{W}
//! Creature — Dwarf Cleric, 3/4
//!
//! Assist (Another player can pay up to {5} of this spell's cost.)
//! When this creature enters, creatures your team controls get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenLightsmith
    .abilities(&[when_enters(&modify(
        permanents(Filter::All(&[Filter::Types(Types::CREATURE), your_teams()])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .casting(&[CastingOption::Assist])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
