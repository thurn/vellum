// Generated from the card store by `just card header`: notes go below the end marker.
//! Lumbering Megasloth {10}{G}{G}
//! Creature — Sloth Mutant, 8/8
//!
//! This spell costs {1} less to cast for each counter among players and permanents.
//! Trample
//! This creature enters tapped.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LumberingMegasloth
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Sum(
                &Amount::AllPlayerCounters(Players::EachPlayer),
                &Amount::AllCounters(&permanents(Filter::Any)),
            )),
        ))
        .on_the_stack(),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SLOTH: &str = Card::LumberingMegasloth;
    const BEARS: &str = Card::GrizzlyBears;

    const fn setup(name: &'static str) -> Scenario {
        Scenario::new(name)
            .at(2, P0, TurnStep::PrecombatMain)
            .hand(P0, &[SLOTH])
            .battlefield(P0, &[Card::Forest, Card::Forest])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
    }

    pub const SCENARIOS: &[Scenario] = &[
        setup("Lumbering Megasloth counts counters on permanents and players")
            .permanents(
                P0,
                &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 8)],
            )
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Poison,
                    count: 2,
                }],
            )
            .actions(&[
                ME.casts(SLOTH),
                Resolve,
                ME.controls(SLOTH, 1),
                ME.tapped(SLOTH, 1),
            ]),
        setup("Lumbering Megasloth reduction stops at zero generic mana")
            .permanents(
                P0,
                &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 15)],
            )
            .actions(&[ME.casts(SLOTH), Resolve, ME.controls(SLOTH, 1)]),
        Scenario::new("Lumbering Megasloth costs less for energy and loyalty counters")
            .interaction(&[
                Card::AetherHerder,
                Card::ArlinnKord,
                Card::AdaptiveShimmerer,
            ])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .permanents(
                P0,
                &[
                    Permanent::new("Adaptive Shimmerer").counters(CounterKind::PlusOne, 3),
                    Permanent::new("Forest"),
                    Permanent::new("Forest"),
                    Permanent::new("Forest"),
                    Permanent::new("Forest"),
                    Permanent::new("Forest"),
                    Permanent::new("Forest"),
                    Permanent::new("Forest"),
                    Permanent::new("Forest"),
                ],
            )
            .hand(P0, &[Card::LumberingMegasloth, Card::AetherHerder])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::ArlinnKord])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::AetherHerder),
                Action::cast(P0, Card::LumberingMegasloth),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::LumberingMegasloth,
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::Forest,
                    count: 8,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: Card::Forest,
                    count: 0,
                }),
            ]),
    ];
}
