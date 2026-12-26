// Generated from the card store by `just card header`: notes go below the end marker.
//! Expel from Orazca {1}{U}
//! Instant
//!
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! Return target nonland permanent to its owner's hand. If you have the city's blessing, you may
//! put that permanent on top of its owner's library instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExpelFromOrazca
    .keywords(Keywords::ASCEND)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Not(&Filter::Types(
            Types::LAND,
        ))))
        .effect(&if_else(
            Condition::Holds(you(), PlayerDesignation::CitysBlessing),
            &sequence(&[
                may(you(), &put_into_library(target(), LibraryPosition::Top)),
                if_then(Condition::Not(&Condition::Did), &return_to_hand(target())),
            ]),
            &return_to_hand(target()),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
