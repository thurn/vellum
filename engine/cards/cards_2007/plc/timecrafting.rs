// Generated from the card store by `just card header`: notes go below the end marker.
//! Timecrafting {X}{R}
//! Instant
//!
//! Choose one —
//! • Remove X time counters from target permanent or suspended card.
//! • Put X time counters on target permanent with a time counter on it or suspended card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Permanent with a time counter on it or suspended card".
const TIMED: Filter = Filter::AnyOf(&[
    Filter::All(&[
        Filter::InZone(Zone::Battlefield),
        with_counter(CounterKind::Time),
    ]),
    Filter::Suspended,
]);

pub static CARD: CardDef = Printed::Timecrafting
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::Counters(CounterEffect::RemoveCounters {
                objects: target(),
                kind: Some(CounterKind::Time),
                count: Amount::X,
                up_to: false,
            }),
            &[TargetSpec::permanent_or_exiled(
                Filter::PERMANENT_OR_SUSPENDED,
            )],
        ),
        Mode::new(
            &Effect::AddCounters {
                objects: target(),
                kind: CounterKind::Time,
                count: Amount::X,
            },
            &[TargetSpec::permanent_or_exiled(TIMED)],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CRAFT: &str = Card::Timecrafting;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("It removes X time counters from a suspended card, which is cast")
            .interaction(&[Card::RiftBolt])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::RiftBolt, CRAFT])
            .actions(&[
                ME.activates(Card::RiftBolt, 1),
                ME.casts(CRAFT),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.x(2),
                ME.targets(Card::RiftBolt),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::RiftBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        Scenario::new("It puts X time counters on a permanent with a time counter on it")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .permanents(
                P1,
                &[
                    Permanent::new(Prop::Artifact).counters(CounterKind::Time, 1),
                    Permanent::new(Prop::Vanilla).counters(CounterKind::Time, 1),
                ],
            )
            .hand(P0, &[CRAFT])
            .actions(&[
                ME.casts(CRAFT),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.x(3),
                ME.targets(Prop::Artifact),
                Resolve,
                THEM.counters(Prop::Artifact, CounterKind::Time, 4),
                THEM.counters(Prop::Vanilla, CounterKind::Time, 1),
            ]),
        Scenario::new("With X equal to 0, it removes no time counters")
            .battlefield(P0, &[Card::Mountain, Card::Mountain])
            .permanents(
                P1,
                &[Permanent::new(Prop::Artifact).counters(CounterKind::Time, 2)],
            )
            .hand(P0, &[CRAFT])
            .actions(&[
                ME.casts(CRAFT),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.x(0),
                ME.targets(Prop::Artifact),
                Resolve,
                THEM.counters(Prop::Artifact, CounterKind::Time, 2),
            ]),
    ];
}
