// Generated from the card store by `just card header`: notes go below the end marker.
//! Thran Vigil {1}{B}
//! Enchantment
//!
//! Whenever one or more artifact and/or creature cards leave your graveyard during your turn, put a
//! +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThranVigil
    .abilities(&[Ability::triggered(
        &Trigger::leaves_graveyard(
            Players::You,
            Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
        )
        .batched(),
    )
    .triggers_while(&Condition::TurnOf(Players::You))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[creature(), yours()]),
    ))
    .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
