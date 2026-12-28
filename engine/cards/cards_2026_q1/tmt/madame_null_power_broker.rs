// Generated from the card store by `just card header`: notes go below the end marker.
//! Madame Null, Power Broker {2}{B}
//! Legendary Creature — Demon Advisor, 1/3
//!
//! Deathtouch
//! Whenever another creature you control enters, you may pay life equal to its power. If you do,
//! put that many +1/+1 counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const ANOTHER_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MadameNullPowerBroker
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&ANOTHER_ENTERS).effect(&with_saved_count(
            &Amount::Power(Objects::TriggeredOn),
            &sequence(&[
                may_pay_cost(
                    you(),
                    Cost::of(mana(""), &[CostPart::LifeFor(&Amount::Carried)]),
                ),
                if_then(
                    if_you_do(),
                    &Effect::AddCounters {
                        objects: Objects::TriggeredOn,
                        kind: CounterKind::PlusOne,
                        count: Amount::Carried,
                    },
                ),
            ]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MADAME: &str = Card::MadameNullPowerBroker;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Paying 2 life gives the entering creature two counters")
            .battlefield(P0, &[MADAME, Card::Island, Card::Island])
            .hand(P0, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.yes(),
                ME.life(18),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 2),
            ]),
        Scenario::new("Declining the life payment puts no counters")
            .battlefield(P0, &[MADAME, Card::Island, Card::Island])
            .hand(P0, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.no(),
                ME.life(20),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("A player with less life than the power is not asked to pay")
            .life(P0, 1)
            .battlefield(P0, &[MADAME, Card::Island, Card::Island])
            .hand(P0, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.life(1),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 0),
            ]),
    ];
}
