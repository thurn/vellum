// Generated from the card store by `just card header`: notes go below the end marker.
//! Overseer of Vault 76 {2}{W}
//! Legendary Creature — Human Advisor, 3/3
//!
//! First Contact — Whenever Overseer of Vault 76 or another creature you control with power 3 or
//! less enters, put a quest counter on Overseer of Vault 76.
//! At the beginning of combat on your turn, you may remove three quest counters from among
//! permanents you control. When you do, put a +1/+1 counter on each creature you control and they
//! gain vigilance until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_most(3),
    ])),
);

pub static CARD: CardDef = Printed::OverseerOfVault76
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::Quest, 1)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                may_pay_cost(
                    Players::You,
                    Cost::of_parts(&[CostPart::remove_counters_among(
                        CounterKind::Quest,
                        3,
                        Filter::Whose(&Players::You),
                    )]),
                ),
                reflexive(Condition::Did, 2),
            ]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&sequence(&[
            add_counters(
                permanents(Filter::All(&[creature(), yours()])),
                CounterKind::PlusOne,
                1,
            ),
            modify(
                permanents(Filter::All(&[creature(), yours()])),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::Name)]),
        Wording::of(2).joined(&[Join::And]),
    ])
    .flavor_words(&[FlavorWord::new(0, "First Contact")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OVERSEER: &str = Card::OverseerOfVault76;
    const BEARS: &str = Card::GrizzlyBears;

    const fn setup(name: &'static str) -> Scenario {
        Scenario::new(name)
            .at(2, P1, TurnStep::End)
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
    }

    pub const SCENARIOS: &[Scenario] = &[
        setup("Overseer of Vault 76 removes three quest counters and buffs the team")
            .permanents(
                P0,
                &[
                    Permanent::new(OVERSEER).counters(CounterKind::Quest, 3),
                    Permanent::new(BEARS),
                ],
            )
            .actions(&[
                advance_to(3, TurnStep::BeginningOfCombat),
                Resolve,
                ME.yes(),
                Resolve,
                ME.counters(OVERSEER, CounterKind::Quest, 0),
                ME.counters(BEARS, CounterKind::PlusOne, 1),
                ME.counters(OVERSEER, CounterKind::PlusOne, 1),
            ]),
        setup("Overseer of Vault 76 with two quest counters pays nothing and buffs nobody")
            .permanents(
                P0,
                &[
                    Permanent::new(OVERSEER).counters(CounterKind::Quest, 2),
                    Permanent::new(BEARS),
                ],
            )
            .actions(&[
                advance_to(3, TurnStep::BeginningOfCombat),
                Resolve,
                stack(0),
                ME.counters(OVERSEER, CounterKind::Quest, 2),
                ME.counters(BEARS, CounterKind::PlusOne, 0),
            ]),
        setup("Overseer of Vault 76 declined leaves the quest counters")
            .permanents(
                P0,
                &[Permanent::new(OVERSEER).counters(CounterKind::Quest, 3)],
            )
            .actions(&[
                advance_to(3, TurnStep::BeginningOfCombat),
                Resolve,
                ME.no(),
                stack(0),
                ME.counters(OVERSEER, CounterKind::Quest, 3),
            ]),
        setup("Overseer of Vault 76 takes quest counters from two permanents")
            .permanents(
                P0,
                &[
                    Permanent::new(OVERSEER).counters(CounterKind::Quest, 1),
                    Permanent::new(BEARS).counters(CounterKind::Quest, 2),
                ],
            )
            .actions(&[
                advance_to(3, TurnStep::BeginningOfCombat),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.picks_up_to(BEARS),
                Resolve,
                ME.counters(OVERSEER, CounterKind::Quest, 0),
                ME.counters(BEARS, CounterKind::Quest, 0),
                ME.counters(BEARS, CounterKind::PlusOne, 1),
            ]),
        setup("Overseer of Vault 76 declines to take quest counters from two permanents")
            .permanents(
                P0,
                &[
                    Permanent::new(OVERSEER).counters(CounterKind::Quest, 1),
                    Permanent::new(BEARS).counters(CounterKind::Quest, 2),
                ],
            )
            .actions(&[
                advance_to(3, TurnStep::BeginningOfCombat),
                Resolve,
                ME.done_picking(),
                stack(0),
                ME.counters(OVERSEER, CounterKind::Quest, 1),
                ME.counters(BEARS, CounterKind::Quest, 2),
                ME.counters(BEARS, CounterKind::PlusOne, 0),
            ]),
    ];
}
