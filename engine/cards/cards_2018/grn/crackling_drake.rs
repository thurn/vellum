// Generated from the card store by `just card header`: notes go below the end marker.
//! Crackling Drake {U}{U}{R}{R}
//! Creature — Drake, */4
//!
//! Flying
//! Crackling Drake's power is equal to the total number of instant and sorcery cards you own in
//! exile and in your graveyard.
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const INSTANT_OR_SORCERY: Filter = Filter::Types(Types::INSTANT.union(Types::SORCERY));

pub static CARD: CardDef = Printed::CracklingDrake
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Sum(
                &Amount::Count(&Objects::All {
                    zone: Zone::Exile,
                    filter: Filter::All(&[Filter::Owned(&Players::You), INSTANT_OR_SORCERY]),
                }),
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    INSTANT_OR_SORCERY,
                )),
            ))],
        }),
        when_enters(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
