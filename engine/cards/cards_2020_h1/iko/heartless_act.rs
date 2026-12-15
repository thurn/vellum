// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartless Act {1}{B}
//! Instant
//!
//! Choose one —
//! • Destroy target creature with no counters on it.
//! • Remove up to three counters from target creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartlessAct
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&with_any_counter()),
                ]))],
            ),
            Mode::new(
                &remove_up_to_counters(target(), None, 3),
                &[TargetSpec::creature()],
            ),
        ],
        spree: false,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::HeartlessAct;
    const BATTLEGROWTH: &str = Card::Battlegrowth;
    const CREATURE: &str = Prop::GreenWhiteCreature;
    const LANDS: &[&str] = &[Card::Swamp, Card::Swamp, Card::Forest];

    const BASE: Scenario = Scenario::setup().hand(P0, &[SPELL]).battlefield(P0, LANDS);

    const fn mode(n: u8) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n: n as u64 })
    }

    const fn with_counters(kind: CounterKind, n: u8) -> Permanent {
        Permanent::new(CREATURE).counters(kind, n)
    }

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Heartless Act destroys a creature with no counters on it")
            .battlefield(P1, &[CREATURE])
            .actions(&[
                ME.casts(SPELL),
                mode(0),
                Resolve,
                THEM.controls(CREATURE, 0),
            ]),
        // Only the creature with no counters is among the destroy mode's targets, so it is
        // destroyed and the one with a counter stays.
        BASE.titled("The destroy mode can't target a creature with a counter on it")
            .permanents(P1, &[with_counters(CounterKind::PlusOne, 1)])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(SPELL),
                mode(0),
                Resolve,
                THEM.controls(Prop::GreenCreature, 0),
                THEM.controls(CREATURE, 1),
            ]),
        BASE.titled("Heartless Act removes up to three of five +1/+1 counters")
            .permanents(P1, &[with_counters(CounterKind::PlusOne, 5)])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                ME.removes_counter(CounterKind::PlusOne),
                ME.removes_counter(CounterKind::PlusOne),
                ME.removes_counter(CounterKind::PlusOne),
                THEM.counters(CREATURE, CounterKind::PlusOne, 2),
            ]),
        // The caster chooses the counters, and they may be of different kinds.
        BASE.titled("Heartless Act removes a stun counter and a +1/+1 counter")
            .interaction(&[BATTLEGROWTH])
            .hand(P0, &[SPELL, BATTLEGROWTH])
            .permanents(
                P1,
                &[
                    with_counters(CounterKind::Stun, 1),
                    Permanent::new(Prop::GreenCreature).counters(CounterKind::PlusOne, 1),
                ],
            )
            .actions(&[
                ME.casts(BATTLEGROWTH),
                ME.targets(CREATURE),
                Resolve,
                ME.casts(SPELL),
                ME.targets(CREATURE),
                Resolve,
                ME.removes_counter(CounterKind::Stun),
                ME.removes_counter(CounterKind::PlusOne),
                THEM.counters(CREATURE, CounterKind::Stun, 0),
                THEM.counters(CREATURE, CounterKind::PlusOne, 0),
            ]),
        // The creature is a legal target as the spell is cast. A counter put on it in response
        // makes the target illegal, so the spell does nothing.
        BASE.titled("A counter added in response makes the destroy mode do nothing")
            .interaction(&[BATTLEGROWTH])
            .hand(P1, &[BATTLEGROWTH])
            .battlefield(P1, &[CREATURE, Card::Forest])
            .actions(&[
                ME.casts(SPELL),
                mode(0),
                THEM.casts(BATTLEGROWTH),
                Resolve,
                THEM.controls(CREATURE, 1),
                THEM.counters(CREATURE, CounterKind::PlusOne, 1),
            ]),
    ];
}
