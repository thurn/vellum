// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroan Skyguard {1}{W}
//! Creature — Human Soldier, 1/1
//!
//! Flying
//! Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on this
//! creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkroanSkyguard
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SKYGUARD: &str = Card::AkroanSkyguard;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Giant Growth on Akroan Skyguard gives a +1/+1 counter before +3/+3")
            .interaction(&[Card::GiantGrowth])
            .battlefield(P0, &[SKYGUARD, Card::Forest])
            .hand(P0, &[Card::GiantGrowth])
            .actions(&[
                ME.casts(Card::GiantGrowth),
                Resolve,
                ME.counters(SKYGUARD, CounterKind::PlusOne, 1),
                ME.pt(SKYGUARD, 2, 2),
                Resolve,
                ME.pt(SKYGUARD, 5, 5),
            ]),
        Scenario::new("Casting a spell targeting another creature does not trigger heroic")
            .interaction(&[Card::GiantGrowth])
            .battlefield(P0, &[SKYGUARD, Prop::Vanilla, Card::Forest])
            .hand(P0, &[Card::GiantGrowth])
            .actions(&[
                ME.casts(Card::GiantGrowth),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.counters(SKYGUARD, CounterKind::PlusOne, 0),
                ME.pt(SKYGUARD, 1, 1),
            ]),
        Scenario::new("Opponent's spell targeting Akroan Skyguard does not trigger heroic")
            .interaction(&[Card::GiantGrowth])
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .hand(P0, &[SKYGUARD])
            .battlefield(P1, &[Card::Forest])
            .hand(P1, &[Card::GiantGrowth])
            .actions(&[
                ME.casts(SKYGUARD),
                THEM.passes(),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                advance_to(1, TurnStep::End),
                ME.passes(),
                THEM.passes(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::GiantGrowth),
                ME.counters(SKYGUARD, CounterKind::PlusOne, 0),
                ME.pt(SKYGUARD, 4, 4),
            ]),
        Scenario::new("Spell targeting Akroan Skyguard and another creature triggers heroic")
            .interaction(&[Card::PreyUpon])
            .battlefield(P0, &[SKYGUARD, Card::Forest])
            .hand(P0, &[Card::PreyUpon])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::PreyUpon),
                Resolve,
                ME.counters(SKYGUARD, CounterKind::PlusOne, 1),
                ME.pt(SKYGUARD, 2, 2),
                Resolve,
                ME.has(Zone::Graveyard, SKYGUARD, 1),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
