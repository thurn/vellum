// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightmare Incursion {5}{B}
//! Sorcery
//!
//! Search target player's library for up to X cards, where X is the number of Swamps you control,
//! and exile them. Then that player shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightmareIncursion
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::player())
        .effect(&Effect::SearchZones {
            searcher: Players::You,
            owner: &target_player(),
            zones: &[Zone::Library],
            // A search for "up to" a number may find fewer, which one for `Filter::Any` may not.
            filter: Filter::All(&[]),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Whose(&Players::You),
            ]))),
            found: Found::Exile,
            either: false,
        })])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::StopThen])])
    .card();
