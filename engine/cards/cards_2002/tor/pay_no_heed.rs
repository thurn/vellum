// Generated from the card store by `just card header`: notes go below the end marker.
//! Pay No Heed {W}
//! Instant
//!
//! Prevent all damage a source of your choice would deal this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PayNoHeed
    .abilities(&[Ability::spell().effect(&prevent_all_from_chosen_source(
        Recipients::Both(
            Players::EachPlayer,
            Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Any,
            },
        ),
    ))])
    .card();
