// Generated from the card store by `just card header`: notes go below the end marker.
//! Extract {U}
//! Sorcery
//!
//! Search target player's library for a card and exile it. Then that player shuffles.
// End of the generated card header.
// Provisional (unread 5f951a5601d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Extract
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::SearchZones {
            searcher: Players::You,
            owner: &target_player(),
            zones: &[Zone::Library],
            filter: Filter::Any,
            count: Amount::Fixed(1),
            found: Found::Exile,
            either: false,
        })])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And, Join::StopThen])
        .refers(&[(0, Reference::It)])])
    .card();
