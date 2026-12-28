// Generated from the card store by `just card header`: notes go below the end marker.
//! Acquire {3}{U}{U}
//! Sorcery
//!
//! Search target opponent's library for an artifact card and put that card onto the battlefield
//! under your control. Then that player shuffles.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Acquire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::SearchZones {
            searcher: Players::You,
            owner: &target_player(),
            zones: &[Zone::Library],
            filter: Filter::Types(Types::ARTIFACT),
            count: Amount::Fixed(1),
            found: Found::ThatCardOntoBattlefield,
            either: false,
        })])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
