// Generated from the card store by `just card header`: notes go below the end marker.
//! Anointer of Valor {5}{W}
//! Creature — Angel, 3/5
//!
//! Flying
//! Whenever a creature attacks, you may pay {3}. When you do, put a +1/+1 counter on that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::AnointerOfValor
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            Subject::A(Filter::Types(Types::CREATURE)),
        ))
        .effect(&sequence(&[
            may_pay(you(), mana("{3}")),
            reflexive_carrying_objects(Condition::Did, 1, &Objects::TriggeredOn),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&add_counters(
            Objects::Carried,
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ANOINTER: &str = Card::AnointerOfValor;
    const ELK: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Paying {3} puts one counter on the creature that attacked")
            .battlefield(
                P0,
                &[
                    ANOINTER,
                    ELK,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .actions(&[
                ME.attacks_with(ELK),
                ME.done_attacking(),
                Resolve,
                ME.yes(),
                Resolve,
                ME.counters(ELK, CounterKind::PlusOne, 1),
                ME.tapped(Card::Plains, 3),
            ]),
        Scenario::new("An opponent's attacker gets the counter you pay for")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[ANOINTER, Card::Plains, Card::Plains, Card::Plains])
            .battlefield(P1, &[ELK])
            .actions(&[
                THEM.attacks_with(ELK),
                Resolve,
                ME.yes(),
                Resolve,
                THEM.counters(ELK, CounterKind::PlusOne, 1),
                ME.tapped(Card::Plains, 3),
            ]),
        Scenario::new("An attacker that leaves in response gets no counter")
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    ANOINTER,
                    ELK,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.passes(),
                ME.passes(),
                ME.attacks_with(ELK),
                ME.done_attacking(),
                Resolve,
                ME.yes(),
                ME.casts(Card::LightningBolt),
                ME.targets(ELK),
                Resolve,
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, ELK, 1),
                ME.counters(ANOINTER, CounterKind::PlusOne, 0),
            ]),
    ];
}
