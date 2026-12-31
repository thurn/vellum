// Generated from the card store by `just card header`: notes go below the end marker.
//! Snow Hound {2}{W}
//! Creature — Dog, 1/1
//!
//! {1}, {T}: Return this creature and target green or blue creature you control to their owner's
//! hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnowHound
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Colors(Colors::GREEN),
                    ]),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Colors(Colors::BLUE),
                    ]),
                ]),
            ))
            .effect(&return_to_hand(Objects::And(&this(), &target())))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
