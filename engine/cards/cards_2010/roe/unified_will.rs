// Generated from the card store by `just card header`: notes go below the end marker.
//! Unified Will {1}{U}
//! Instant
//!
//! Counter target spell if you control more creatures than that spell's controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnifiedWill
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&if_then(
            Condition::Compare(
                Amount::Count(&permanents_controlled_by(&Players::You, creature())),
                Comparison::MoreThan,
                Amount::Count(&permanents_controlled_by(
                    &controller_of(target()),
                    creature(),
                )),
            ),
            &counter(target()),
        ))])
    .card();
