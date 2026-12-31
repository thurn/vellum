// Generated from the card store by `just card header`: notes go below the end marker.
//! Long List of the Ents {G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after VI.)
//! I, II, III, IV, V, VI — Note a creature type that hasn't been noted for this Saga. When you next
//! cast a creature spell of that type this turn, that creature enters with an additional +1/+1
//! counter on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LongListOfTheEnts
    .abilities(&[
        Ability::chapters::<1, 6>().effect(&sequence(&[note_unnoted_creature_type(), delay(1)])),
        Ability::triggered(
            &Trigger::casts(Players::You, creature())
                .next_this_turn()
                .of_the_chosen_type(),
        )
        .effect(&enters_with_additional(
            Objects::TriggeredOn,
            CounterKind::PlusOne,
            Amount::Fixed(1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Long List of the Ents gives a counter to each noted creature type once")
                .interaction(&[
                    Card::AugmentingAutomaton,
                    Card::LlanowarElves,
                    Card::WoodlandChangeling,
                ])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
                .hand(
                    P0,
                    &[
                        Card::LongListOfTheEnts,
                        Card::Memnite,
                        Card::AugmentingAutomaton,
                        Card::GrizzlyBears,
                        "Bear Cub",
                        Card::WoodlandChangeling,
                        Card::LlanowarElves,
                        Card::BalduvianBears,
                        Card::CentaurCourser,
                    ],
                )
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::LongListOfTheEnts),
                    Action::answer(
                        P0,
                        DecisionKind::ChooseObject,
                        Pick::Named { name: "Construct" },
                    ),
                    Action::pass(P0),
                    Action::cast(P0, Card::Memnite),
                    Action::cast(P0, Card::AugmentingAutomaton),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::answer(P0, DecisionKind::ChooseObject, Pick::Named { name: "Bear" }),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::cast(P0, Card::GrizzlyBears),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::answer(
                        P0,
                        DecisionKind::ChooseObject,
                        Pick::Named { name: "Warrior" },
                    ),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::cast(P0, "Bear Cub"),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::answer(
                        P0,
                        DecisionKind::ChooseObject,
                        Pick::Named { name: "Centaur" },
                    ),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::cast(P0, Card::CentaurCourser),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::answer(
                        P0,
                        DecisionKind::ChooseObject,
                        Pick::Named { name: "Druid" },
                    ),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::cast(P0, Card::BalduvianBears),
                    Action::cast(P0, Card::LlanowarElves),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::answer(P0, DecisionKind::ChooseObject, Pick::Named { name: "Elf" }),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::cast(P0, Card::WoodlandChangeling),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 12,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::Memnite,
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::AugmentingAutomaton,
                        kind: CounterKind::PlusOne,
                        count: 0,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::GrizzlyBears,
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: "Bear Cub",
                        kind: CounterKind::PlusOne,
                        count: 0,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::CentaurCourser,
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::BalduvianBears,
                        kind: CounterKind::PlusOne,
                        count: 0,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::LlanowarElves,
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::WoodlandChangeling,
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                ]),
        ];
}
