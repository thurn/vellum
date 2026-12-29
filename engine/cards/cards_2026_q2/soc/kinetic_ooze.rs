// Generated from the card store by `just card header`: notes go below the end marker.
//! Kinetic Ooze {X}{G}
//! Creature — Ooze, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! When this creature enters, destroy up to one target artifact or enchantment with mana value X or
//! less. If X is 5 or more, you draw a card. If X is 10 or more, double the number of +1/+1
//! counters on any number of other target creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KineticOoze
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::triggered(&Trigger::ENTERS)
            .targeting(&[
                TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
                        Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::X),
                    ]),
                ),
                TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .other()
                    .range(0, u8::MAX),
            ])
            .effect(&sequence(&[
                destroy(target()),
                if_then(
                    Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(5)),
                    &draw(you(), 1),
                ),
                if_then(
                    Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(10)),
                    &double_counters(nth_target(1), CounterKind::PlusOne),
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
