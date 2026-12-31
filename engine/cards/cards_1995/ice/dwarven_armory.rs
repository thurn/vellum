// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Armory {2}{R}{R}
//! Enchantment
//!
//! {2}, Sacrifice a land: Put a +2/+2 counter on target creature. Activate only during any upkeep
//! step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenArmory
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::sacrifice(land())]))
            .target(&TargetSpec::creature())
            .only_if(&Condition::During {
                turn: None,
                point: TurnPoint::Step(TurnStep::Upkeep),
            })
            .effect(&add_counters(target(), CounterKind::PlusTwoPlusTwo, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
