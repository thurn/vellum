// Generated from the card store by `just card header`: notes go below the end marker.
//! The Wise Mothman {1}{B}{G}{U}
//! Legendary Creature — Insect Mutant, 3/3
//!
//! Flying
//! Whenever The Wise Mothman enters or attacks, each player gets a rad counter.
//! Whenever one or more nonland cards are milled, put a +1/+1 counter on each of up to X target
//! creatures, where X is the number of nonland cards milled this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static A_RAD_COUNTER_EACH: Effect = add_player_counters(each_player(), CounterKind::Rad, 1);

pub static CARD: CardDef = Printed::TheWiseMothman
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&A_RAD_COUNTER_EACH),
        whenever_attacks(&A_RAD_COUNTER_EACH).in_paragraph_before(),
        Ability::triggered(&const { Trigger::mills(Players::EachPlayer, nonland(), true) })
            .target(&TargetSpec::up_to_carried(
                TargetKind::Permanent,
                creature(),
            ))
            .where_x()
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The Wise Mothman gives counters to two creatures for three cards")
                .interaction(&[
                    Card::EliteVanguard,
                    Card::Whetstone,
                    Card::BaneslayerAngel,
                    Card::Taiga,
                    Card::Memnite,
                ])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::TheWiseMothman,
                        Card::GrizzlyBears,
                        Card::EliteVanguard,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Whetstone,
                    ],
                )
                .library(
                    P0,
                    &[
                        Card::BaneslayerAngel,
                        Card::Taiga,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .library(
                    P1,
                    &[
                        Card::Memnite,
                        Card::Memnite,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .actions(&[
                    Action::activate(P0, Card::Whetstone, 0),
                    Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 2 }),
                    Action::choose(P0, DecisionKind::Target, Card::TheWiseMothman),
                    Action::choose(P0, DecisionKind::Target, Card::GrizzlyBears),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Taiga"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Baneslayer Angel"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Memnite"),
                        count: 2,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::TheWiseMothman,
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::GrizzlyBears,
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::EliteVanguard,
                        kind: CounterKind::PlusOne,
                        count: 0,
                    }),
                ]),
        ];
}
