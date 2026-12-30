// Generated from the card store by `just card header`: notes go below the end marker.
//! Kavu Runner {3}{R}
//! Creature — Kavu, 3/3
//!
//! This creature has haste as long as no opponent controls a white or blue creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KavuRunner
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    creature(),
                    Filter::Colors(Colors::WHITE.union(Colors::BLUE)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            }),
            Comparison::Equal,
            Amount::Fixed(0),
        )),
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
