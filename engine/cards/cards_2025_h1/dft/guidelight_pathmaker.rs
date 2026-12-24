// Generated from the card store by `just card header`: notes go below the end marker.
//! Guidelight Pathmaker {4}{W}{U}
//! Artifact — Vehicle, 6/5
//!
//! Vigilance
//! When this Vehicle enters, you may search your library for an artifact card and reveal it. Put it
//! onto the battlefield if its mana value is 2 or less. Otherwise, put it into your hand. If you
//! search your library this way, shuffle.
//! Crew 2
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuidelightPathmaker
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::Types(Types::ARTIFACT),
                Found::Sorted {
                    mana_value_at_most: 2,
                    then: PutTo::Battlefield { tapped: false },
                    otherwise: PutTo::Hand { reveal: false },
                },
            ),
        )),
        Ability::crew(2),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
