// Generated from the card store by `just card header`: notes go below the end marker.
//! Lumbering Megasloth {10}{G}{G}
//! Creature — Sloth Mutant, 8/8
//!
//! This spell costs {1} less to cast for each counter among players and permanents.
//! Trample
//! This creature enters tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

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
    ];
}
