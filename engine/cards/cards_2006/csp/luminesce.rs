// Generated from the card store by `just card header`: notes go below the end marker.
//! Luminesce {W}
//! Instant
//!
//! Prevent all damage that black sources and red sources would deal this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BLACK_OR_RED: Filter = Filter::Colors(Colors::BLACK.union(Colors::RED));

pub static CARD: CardDef = Printed::Luminesce
    .abilities(&[Ability::spell().effect(&prevent_all_damage_from(
        &BLACK_OR_RED,
        Recipients::Both(
            each_player(),
            cards_in(Zone::Battlefield, &Players::EachPlayer, Filter::Any),
        ),
    ))])
    .card();
