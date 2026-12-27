// Generated from the card store by `just card header`: notes go below the end marker.
//! Shivan Sand-Mage {2}{R}{R}
//! Creature — Lizard Shaman, 3/2
//!
//! When this creature enters, choose one —
//! • Remove two time counters from target permanent or suspended card.
//! • Put two time counters on target permanent with a time counter on it or suspended card.
//! Suspend 4—{R}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Permanent with a time counter on it or suspended card".
const TIMED: Filter = Filter::AnyOf(&[
    Filter::All(&[
        Filter::InZone(Zone::Battlefield),
        with_counter(CounterKind::Time),
    ]),
    Filter::Suspended,
]);

pub static CARD: CardDef = Printed::ShivanSandMage
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &remove_counters(target(), CounterKind::Time, 2),
                &[TargetSpec::permanent_or_exiled(
                    Filter::PERMANENT_OR_SUSPENDED,
                )],
            ),
            Mode::new(
                &add_counters(target(), CounterKind::Time, 2),
                &[TargetSpec::permanent_or_exiled(TIMED)],
            ),
        ])),
        Ability::suspend(4, mana("{R}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAGE: &str = Card::ShivanSandMage;
    const FIVE_MOUNTAINS: &[&str] = &[Card::Mountain; 5];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("It takes the last counter from a suspended card, which is cast")
            .interaction(&[Card::RiftBolt])
            .battlefield(P0, FIVE_MOUNTAINS)
            .battlefield(P1, &[Prop::Artifact])
            .hand(P0, &[Card::RiftBolt, MAGE])
            .actions(&[
                ME.activates(Card::RiftBolt, 1),
                ME.casts(MAGE),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.targets(Card::RiftBolt),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::RiftBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        Scenario::new("It puts two time counters on a permanent that has one")
            .battlefield(P0, FIVE_MOUNTAINS)
            .permanents(
                P1,
                &[
                    Permanent::new(Prop::Artifact).counters(CounterKind::Time, 1),
                    Permanent::new(Prop::Vanilla).counters(CounterKind::Time, 1),
                ],
            )
            .hand(P0, &[MAGE])
            .actions(&[
                ME.casts(MAGE),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.targets(Prop::Artifact),
                Resolve,
                THEM.counters(Prop::Artifact, CounterKind::Time, 3),
                THEM.counters(Prop::Vanilla, CounterKind::Time, 1),
            ]),
    ];
}
