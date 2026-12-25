// Generated from the card store by `just card header`: notes go below the end marker.
//! Case of the Trampled Garden {2}{G}
//! Enchantment — Case
//!
//! When this Case enters, distribute two +1/+1 counters among one or two target creatures you
//! control.
//! To solve — Creatures you control have total power 8 or greater. (If unsolved, solve at the
//! beginning of your end step.)
//! Solved — Whenever you attack, put a +1/+1 counter on target attacking creature. It gains trample
//! until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ONE_OR_TWO_OF_YOURS: TargetSpec =
    TargetSpec::permanent(creature_you_control()).range(1, 2);

const ATTACKING_CREATURE: TargetSpec = TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Attacking,
]));

const TOTAL_POWER_EIGHT: Condition = Condition::Compare(
    Amount::Power(permanents(creature_you_control())),
    Comparison::AtLeast,
    Amount::Fixed(8),
);

pub static CARD: CardDef = Printed::CaseOfTheTrampledGarden
    .abilities(&[
        when_enters(&distribute_counters(CounterKind::PlusOne, 2)).target(&ONE_OR_TWO_OF_YOURS),
        Ability::to_solve(&TOTAL_POWER_EIGHT),
        Ability::triggered(&Trigger::attack(Players::You))
            .target(&ATTACKING_CREATURE)
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
            ]))
            .solved(),
    ])
    .card();
