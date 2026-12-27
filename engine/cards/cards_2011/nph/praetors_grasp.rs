// Generated from the card store by `just card header`: notes go below the end marker.
//! Praetor's Grasp {1}{B}{B}
//! Sorcery
//!
//! Search target opponent's library for a card and exile it face down. Then that player shuffles.
//! You may play that card for as long as it remains exiled.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SEARCH: Effect = Effect::SearchZones {
    searcher: Players::You,
    owner: &target_player(),
    zones: &[Zone::Library],
    filter: Filter::Any,
    count: Amount::Fixed(1),
    found: Found::ExileFaceDown,
    either: false,
};

pub static CARD: CardDef = Printed::PraetorsGrasp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            SEARCH,
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played(),
            ),
        ]))])
    .card();
