// Generated from the card store by `just card header`: notes go below the end marker.
//! Spare from Evil {1}{W}
//! Instant
//!
//! Creatures you control gain protection from non-Human creatures until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NON_HUMAN_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Subtype(Subtype::Human)),
]);

pub static CARD: CardDef = Printed::SpareFromEvil
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[creature(), Filter::Whose(&Players::You)])),
        &[Modification::AddProtection(Protection::From(
            &NON_HUMAN_CREATURES,
        ))],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
