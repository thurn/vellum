// Generated from the card store by `just card header`: notes go below the end marker.
//! Neverending Torment {4}{B}{B}
//! Sorcery
//!
//! Search target player's library for X cards, where X is the number of cards in your hand, and
//! exile them. Then that player shuffles.
//! Epic (For the rest of the game, you can't cast spells. At the beginning of each of your upkeeps,
//! copy this spell except for its epic ability. You may choose a new target for the copy.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeverendingTorment
    .abilities(&[
        Ability::spell()
            .where_x()
            .target(&TargetSpec::player())
            .effect(&Effect::SearchZones {
                searcher: Players::You,
                owner: &target_player(),
                zones: &[Zone::Library],
                filter: Filter::Any,
                count: Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
                found: Found::Exile,
                either: false,
            }),
        Ability::epic(),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::StopThen])])
    .card();
