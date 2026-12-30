// Generated from the card store by `just card header`: notes go below the end marker.
//! Prismatic Geoscope {5}
//! Artifact
//!
//! This artifact enters tapped.
//! Domain — {T}: Add X mana in any combination of colors, where X is the number of basic land types
//! among lands you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrismaticGeoscope
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana_of(
            Cost::of_parts(&[CostPart::TAP]),
            &[Term::any_combination(Amount::Distinct(
                Quality::BasicLandType,
                &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
            ))],
        )
        .domain(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
