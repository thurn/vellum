// Generated from the card store by `just card header`: notes go below the end marker.
//! Mishra, Artificer Prodigy {1}{U}{B}{R}
//! Legendary Creature — Human Artificer, 4/4
//!
//! Whenever you cast an artifact spell, you may search your graveyard, hand, and/or library for a
//! card with the same name as that spell and put it onto the battlefield. If you search your
//! library this way, shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MishraArtificerProdigy
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ARTIFACT),
    ))
    .effect(&may(
        you(),
        &Effect::SearchZones {
            searcher: you(),
            owner: &Players::You,
            zones: &[Zone::Graveyard, Zone::Hand, Zone::Library],
            filter: Filter::SameNameAs(&Objects::TriggeredOn),
            count: Amount::Fixed(1),
            found: Found::OntoBattlefield,
            either: true,
        },
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
