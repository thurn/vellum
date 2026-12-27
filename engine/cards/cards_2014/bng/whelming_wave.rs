// Generated from the card store by `just card header`: notes go below the end marker.
//! Whelming Wave {2}{U}{U}
//! Sorcery
//!
//! Return all creatures to their owners' hands except for Krakens, Leviathans, Octopuses, and
//! Serpents.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhelmingWave
    .abilities(&[
        Ability::spell().effect(&return_to_hand(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Kraken)),
            Filter::Not(&Filter::Subtype(Subtype::Leviathan)),
            Filter::Not(&Filter::Subtype(Subtype::Octopus)),
            Filter::Not(&Filter::Subtype(Subtype::Serpent)),
        ])))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
