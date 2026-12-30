// Generated from the card store by `just card header`: notes go below the end marker.
//! Denying Wind {7}{U}{U}
//! Sorcery
//!
//! Search target player's library for up to seven cards and exile them. Then that player shuffles.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A search for "up to" seven: the searcher may find fewer.
const ANY_CARD: Filter = Filter::All(&[]);

pub static CARD: CardDef = Printed::DenyingWind
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::SearchZones {
            searcher: Players::You,
            owner: &target_player(),
            zones: &[Zone::Library],
            filter: ANY_CARD,
            count: Amount::Fixed(7),
            found: Found::Exile,
            either: false,
        })])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::StopThen])])
    .card();
