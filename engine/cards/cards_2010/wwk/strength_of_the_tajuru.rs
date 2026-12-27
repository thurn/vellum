// Generated from the card store by `just card header`: notes go below the end marker.
//! Strength of the Tajuru {X}{G}{G}
//! Instant
//!
//! Multikicker {1} (You may pay an additional {1} any number of times as you cast this spell.)
//! Choose target creature, then choose another target creature for each time this spell was kicked.
//! Put X +1/+1 counters on each of them.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrengthOfTheTajuru
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one_and_one_for_each_kick(
            TargetKind::Permanent,
            creature(),
        ))
        .effect(&Effect::AddCounters {
            objects: target(),
            kind: CounterKind::PlusOne,
            count: Amount::X,
        })])
    .casting(&[CastingOption::Multikicker(mana("{1}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
