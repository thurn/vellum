// Generated from the card store by `just card header`: notes go below the end marker.
//! Urdnan, Dromoka Warrior {1}{W}
//! Legendary Creature — Human Warrior, 1/1
//!
//! When Urdnan enters, put a +1/+1 counter on target creature.
//! Whenever you attack, target attacking creature with a +1/+1 counter on it gains first strike
//! until end of turn. If that creature has two or more +1/+1 counters on it, it gains double strike
//! until end of turn instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrdnanDromokaWarrior
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            creature(),
            Declared::at_least(1),
        ))
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Attacking,
            with_counter(CounterKind::PlusOne),
        ])))
        .effect(&if_else(
            Condition::Compare(
                Amount::Counters(target(), CounterKind::PlusOne),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ),
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            ),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
