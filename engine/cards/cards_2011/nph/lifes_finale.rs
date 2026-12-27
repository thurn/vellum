// Generated from the card store by `just card header`: notes go below the end marker.
//! Life's Finale {4}{B}{B}
//! Sorcery
//!
//! Destroy all creatures, then search target opponent's library for up to three creature cards and
//! put them into their graveyard. Then that player shuffles.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LifesFinale
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            destroy(permanents(Filter::Types(Types::CREATURE))),
            Effect::SearchZones {
                searcher: Players::You,
                owner: &target_player(),
                zones: &[Zone::Library],
                filter: Filter::Types(Types::CREATURE),
                count: Amount::Fixed(3),
                found: Found::IntoGraveyard,
                either: false,
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::StopThen])])
    .card();
