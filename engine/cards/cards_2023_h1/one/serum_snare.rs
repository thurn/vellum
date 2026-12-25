// Generated from the card store by `just card header`: notes go below the end marker.
//! Serum Snare {1}{U}
//! Instant
//!
//! Return target nonland permanent to its owner's hand. If that permanent had mana value 3 or less,
//! proliferate. (Choose any number of permanents and/or players, then give each another counter of
//! each kind already there.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerumSnare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::Compare(
                    Amount::ManaValue(target()),
                    Comparison::AtMost,
                    Amount::Fixed(3),
                ),
                &Effect::Proliferate,
            ),
        ]))])
    .card();
