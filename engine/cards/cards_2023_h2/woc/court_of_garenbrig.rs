// Generated from the card store by `just card header`: notes go below the end marker.
//! Court of Garenbrig {1}{G}{G}
//! Enchantment
//!
//! When this enchantment enters, you become the monarch.
//! At the beginning of your upkeep, distribute two +1/+1 counters among up to two target creatures.
//! Then if you're the monarch, double the number of +1/+1 counters on each creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UPKEEP: Effect = sequence(&[
    distribute_counters(CounterKind::PlusOne, 2),
    if_then(
        Condition::Holds(Players::You, PlayerDesignation::Monarch),
        &double_counters(permanents(creature_you_control()), CounterKind::PlusOne),
    ),
]);

pub static CARD: CardDef = Printed::CourtOfGarenbrig
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::creature().range(0, 2))
            .effect(&UPKEEP),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::StopThen])])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Court of Garenbrig splits its counters before doubling them")
                .interaction(&[Card::BondBeetle])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        "Grizzly Bears",
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .hand(P0, &[Card::CourtOfGarenbrig, Card::BondBeetle])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, Card::BondBeetle),
                    Action::choose(P0, DecisionKind::Target, Card::BondBeetle),
                    Action::cast(P0, Card::CourtOfGarenbrig),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 2 }),
                    Action::choose(P0, DecisionKind::Target, "Grizzly Bears"),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::Draw,
                    },
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: "Grizzly Bears",
                        kind: CounterKind::PlusOne,
                        count: 2,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::BondBeetle,
                        kind: CounterKind::PlusOne,
                        count: 4,
                    }),
                ]),
        ];
}
