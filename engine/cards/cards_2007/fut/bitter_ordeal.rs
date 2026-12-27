// Generated from the card store by `just card header`: notes go below the end marker.
//! Bitter Ordeal {2}{B}
//! Sorcery
//!
//! Search target player's library for a card and exile it. Then that player shuffles.
//! Gravestorm (When you cast this spell, copy it for each permanent put into a graveyard this turn.
//! You may choose new targets for the copies.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BitterOrdeal
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&Effect::SearchZones {
                searcher: Players::You,
                owner: &target_player(),
                zones: &[Zone::Library],
                filter: Filter::Any,
                count: Amount::Fixed(1),
                found: Found::Exile,
                either: false,
            }),
        Ability::gravestorm(),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And, Join::StopThen])
        .refers(&[(0, Reference::It)])])
    .card();
