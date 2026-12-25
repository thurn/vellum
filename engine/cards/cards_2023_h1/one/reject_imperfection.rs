// Generated from the card store by `just card header`: notes go below the end marker.
//! Reject Imperfection {1}{U}{U}
//! Instant
//!
//! Counter target spell. If that spell's mana value was 3 or less, proliferate. (Choose any number
//! of permanents and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RejectImperfection
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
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
