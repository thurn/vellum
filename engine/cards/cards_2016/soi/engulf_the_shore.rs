// Generated from the card store by `just card header`: notes go below the end marker.
//! Engulf the Shore {3}{U}
//! Instant
//!
//! Return to their owners' hands all creatures with toughness less than or equal to the number of
//! Islands you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EngulfTheShore
    .abilities(&[
        Ability::spell().effect(&return_to_hand(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::stat(
                Stat::Toughness,
                Comparison::AtMost,
                StatValue::Amount(&Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Island),
                    Filter::Whose(&Players::You),
                ])))),
            ),
        ])))),
    ])
    .card();
