// Generated from the card store by `just card header`: notes go below the end marker.
//! Ignite Disorder {1}{R}
//! Instant
//!
//! Ignite Disorder deals 3 damage divided as you choose among one, two, or three target white
//! and/or blue creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IgniteDisorder
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::permanent(Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::WHITE),
                ]),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::BLUE)]),
            ]))
            .range(1, 3),
        )
        .effect(&deal_divided(3))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
