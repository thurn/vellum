// Generated from the card store by `just card header`: notes go below the end marker.
//! Regenerations Restored {W}{U}
//! Enchantment
//!
//! Vanishing 12 (This enchantment enters with twelve time counters on it. At the beginning of your
//! upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
//! Whenever one or more time counters are removed from this enchantment, scry 1 and you gain 1
//! life. Then if this enchantment has no time counters on it, exile it. When you do, take an extra
//! turn after this one.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::RegenerationsRestored
    .abilities(&[
        Ability::vanishing(12),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
        Ability::triggered(&Trigger::counters_removed(CounterKind::Time, Subject::This)).effect(
            &sequence(&[
                scry(you(), 1),
                gain_life(you(), 1),
                if_then(
                    Condition::Compare(
                        Amount::Counters(Objects::This, CounterKind::Time),
                        Comparison::Equal,
                        Amount::Fixed(0),
                    ),
                    &sequence(&[exile(this()), reflexive(Condition::Did, 4)]),
                ),
            ]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&extra_turn(you())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
