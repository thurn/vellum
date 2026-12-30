// Generated from the card store by `just card header`: notes go below the end marker.
//! Celebrate the Harvest {3}{G}
//! Sorcery
//!
//! Search your library for up to X basic land cards, where X is the number of different powers
//! among creatures you control. Put those cards onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CelebrateTheHarvest
    .abilities(&[Ability::spell().where_x().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        count: Amount::Distinct(
            Quality::Power,
            &permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
        ),
        found: Found::OntoBattlefieldTapped,
    })])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
