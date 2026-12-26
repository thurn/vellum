// Generated from the card store by `just card header`: notes go below the end marker.
//! Perilous Voyage {1}{U}
//! Instant
//!
//! Return target nonland permanent you don't control to its owner's hand. If its mana value was 2
//! or less, scry 2.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerilousVoyage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Not(&Filter::Whose(&Players::You)),
            ]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::Compare(
                    Amount::ManaValue(target()),
                    Comparison::AtMost,
                    Amount::Fixed(2),
                ),
                &scry(you(), 2),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
