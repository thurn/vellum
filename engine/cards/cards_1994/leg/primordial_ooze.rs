// Generated from the card store by `just card header`: notes go below the end marker.
//! Primordial Ooze {R}
//! Creature — Ooze, 1/1
//!
//! This creature attacks each combat if able.
//! At the beginning of your upkeep, put a +1/+1 counter on this creature. Then you may pay {X},
//! where X is the number of +1/+1 counters on it. If you don't, tap this creature and it deals X
//! damage to you.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COUNTERS: Amount = Amount::Counters(Objects::This, CounterKind::PlusOne);

pub static CARD: CardDef = Printed::PrimordialOoze
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            may_pay_cost(you(), Cost::part(&CostPart::GenericFor(&COUNTERS))),
            if_then(
                Condition::Not(&Condition::Did),
                &sequence(&[
                    Effect::Tap(this()),
                    Effect::DealDamage {
                        to: Recipients::Players(Players::You),
                        amount: COUNTERS,
                    },
                ]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::StopThen, Join::Stop, Join::And])
        .refers(&[(3, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
