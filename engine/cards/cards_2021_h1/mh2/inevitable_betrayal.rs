// Generated from the card store by `just card header`: notes go below the end marker.
//! Inevitable Betrayal
//! Sorcery
//!
//! Suspend 3—{1}{U}{U} (Rather than cast this card from your hand, pay {1}{U}{U} and exile it with
//! three time counters on it. At the beginning of your upkeep, remove a time counter. When the last
//! is removed, you may cast it without paying its mana cost.)
//! Search target opponent's library for a creature card and put that card onto the battlefield
//! under your control. Then that player shuffles.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InevitableBetrayal
    .abilities(&[
        Ability::suspend(3, mana("{1}{U}{U}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&Effect::SearchZones {
                searcher: Players::You,
                owner: &target_player(),
                zones: &[Zone::Library],
                filter: Filter::Types(Types::CREATURE),
                count: Amount::Fixed(1),
                found: Found::ThatCardOntoBattlefield,
                either: false,
            }),
    ])
    .wordings(&[Wording::of(3)
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
