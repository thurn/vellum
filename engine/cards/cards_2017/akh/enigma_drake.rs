// Generated from the card store by `just card header`: notes go below the end marker.
//! Enigma Drake {1}{U}{R}
//! Creature — Drake, */4
//!
//! Flying
//! Enigma Drake's power is equal to the number of instant and sorcery cards in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnigmaDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        )))],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
