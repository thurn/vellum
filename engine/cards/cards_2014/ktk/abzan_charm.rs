// Generated from the card store by `just card header`: notes go below the end marker.
//! Abzan Charm {W}{B}{G}
//! Instant
//!
//! Choose one —
//! • Exile target creature with power 3 or greater.
//! • You draw two cards and you lose 2 life.
//! • Distribute two +1/+1 counters among one or two target creatures.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbzanCharm
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &exile(target()),
                &[TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    power_at_least(3),
                ]))],
            ),
            Mode::new(&sequence(&[draw(you(), 2), lose_life(you(), 2)]), &[]),
            Mode::new(
                &distribute_counters(CounterKind::PlusOne, 2),
                &[TargetSpec::creature().range(1, 2)],
            ),
        ],
        spree: false,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHARM: &str = Card::AbzanCharm;
    const BEAR: &str = Prop::GreenCreature;
    const FLIER: &str = Prop::Flier;
    const LANDS: &[&str] = &[Card::Plains, Card::Swamp, Card::Forest];
    const BASE: Scenario = Scenario::setup().battlefield(P0, LANDS).hand(P0, &[CHARM]);
    const COUNTERS: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Plains, Card::Swamp, Card::Forest, BEAR, FLIER])
        .hand(P0, &[CHARM]);

    const fn mode(n: u64) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n })
    }

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Abzan Charm exiles a creature with power three")
            .battlefield(P1, &[BEAR, FLIER, Prop::GreenWhiteCreature])
            .actions(&[
                ME.casts(CHARM),
                mode(0),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(FLIER),
                Resolve,
                THEM.has(Zone::Exile, FLIER, 1),
                THEM.controls(BEAR, 1),
                THEM.controls(Prop::GreenWhiteCreature, 1),
            ]),
        BASE.titled("Abzan Charm draws two cards and costs two life")
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .battlefield(P1, &[FLIER])
            .actions(&[
                ME.casts(CHARM),
                mode(1),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 2),
                ME.life(18),
                THEM.life(20),
            ]),
        COUNTERS
            .titled("Abzan Charm puts two counters on one creature")
            .actions(&[
                ME.casts(CHARM),
                mode(2),
                ME.target_count(1),
                ME.targets(BEAR),
                Resolve,
                ME.counters(BEAR, CounterKind::PlusOne, 2),
                ME.counters(FLIER, CounterKind::PlusOne, 0),
            ]),
        COUNTERS
            .titled("Abzan Charm puts one counter on each of two creatures")
            .actions(&[
                ME.casts(CHARM),
                mode(2),
                ME.target_count(2),
                ME.targets(BEAR),
                Resolve,
                ME.counters(BEAR, CounterKind::PlusOne, 1),
                ME.counters(FLIER, CounterKind::PlusOne, 1),
            ]),
        COUNTERS
            .titled("Abzan Charm loses the counter assigned to an illegal target")
            .battlefield(P1, &[Card::Island; 6])
            .hand(P1, &[Prop::Removal; 2])
            .actions(&[
                ME.casts(CHARM),
                mode(2),
                ME.target_count(2),
                ME.targets(BEAR),
                THEM.casts(Prop::Removal),
                THEM.targets(FLIER),
                Resolve,
                Resolve,
                ME.counters(BEAR, CounterKind::PlusOne, 1),
                ME.has(Zone::Hand, FLIER, 1),
            ]),
    ];
}
