// Generated from the card store by `just card header`: notes go below the end marker.
//! Dead of Winter {2}{B}
//! Sorcery
//!
//! All nonsnow creatures get -X/-X until end of turn, where X is the number of snow permanents you
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of snow permanents you control".
const YOUR_SNOW: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Whose(&Players::You),
    Filter::Supertypes(Supertypes::SNOW),
])));

pub static CARD: CardDef = Printed::DeadOfWinter
    .abilities(&[Ability::spell().where_x().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Supertypes(Supertypes::SNOW)),
        ])),
        &[Modification::minus_pt_by(&YOUR_SNOW, &YOUR_SNOW)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
