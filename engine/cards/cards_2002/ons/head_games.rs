// Generated from the card store by `just card header`: notes go below the end marker.
//! Head Games {3}{B}{B}
//! Sorcery
//!
//! Target opponent puts the cards from their hand on top of their library. Search that player's
//! library for that many cards. The player puts those cards into their hand, then shuffles.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THEY: Players = target_player();
pub static CARD: CardDef = Printed::HeadGames
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            put_into_library(
                cards_in(Zone::Hand, &target_player(), Filter::Any),
                LibraryPosition::Top,
            ),
            Effect::SearchZones {
                searcher: you(),
                owner: &THEY,
                zones: &[Zone::Library],
                filter: Filter::Any,
                count: Amount::ThatMany,
                found: Found::ToHand,
                either: false,
            },
        ]))])
    .card();
