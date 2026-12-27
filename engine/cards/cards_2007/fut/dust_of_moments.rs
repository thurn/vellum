// Generated from the card store by `just card header`: notes go below the end marker.
//! Dust of Moments {2}{W}
//! Instant
//!
//! Choose one —
//! • Remove two time counters from each permanent and each suspended card.
//! • Put two time counters on each permanent with a time counter on it and each suspended card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each permanent and each suspended card".
const ALL: Objects = Objects::And(&permanents(Filter::Any), &SUSPENDED);
/// "Each permanent with a time counter on it and each suspended card".
const TIMED: Objects = Objects::And(&permanents(with_counter(CounterKind::Time)), &SUSPENDED);
const SUSPENDED: Objects = Objects::All {
    zone: Zone::Exile,
    filter: Filter::Suspended,
};

pub static CARD: CardDef = Printed::DustOfMoments
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&remove_counters(ALL, CounterKind::Time, 2), &[]),
        Mode::new(&add_counters(TIMED, CounterKind::Time, 2), &[]),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TIMED: &str = Prop::Artifact;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "It takes the last counter from a suspended card as it takes two from a permanent",
        )
        .interaction(&[Card::RiftBolt])
        .battlefield(
            P0,
            &[Card::Mountain, Card::Plains, Card::Island, Card::Island],
        )
        .permanents(P1, &[Permanent::new(TIMED).counters(CounterKind::Time, 3)])
        .hand(P0, &[Card::RiftBolt, Card::DustOfMoments])
        .actions(&[
            ME.activates(Card::RiftBolt, 1),
            ME.casts(Card::DustOfMoments),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            Resolve,
            THEM.counters(TIMED, CounterKind::Time, 1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, Card::RiftBolt),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
        Scenario::new(
            "The two counters it puts on a suspended card are the two a second one takes",
        )
        .interaction(&[Card::RiftBolt])
        .battlefield(
            P0,
            &[
                Card::Mountain,
                Card::Plains,
                Card::Plains,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .permanents(
            P1,
            &[
                Permanent::new(TIMED).counters(CounterKind::Time, 1),
                Permanent::new(Prop::Vanilla),
            ],
        )
        .hand(
            P0,
            &[Card::RiftBolt, Card::DustOfMoments, Card::DustOfMoments],
        )
        .actions(&[
            ME.activates(Card::RiftBolt, 1),
            ME.casts(Card::DustOfMoments),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            Resolve,
            THEM.counters(TIMED, CounterKind::Time, 3),
            THEM.counters(Prop::Vanilla, CounterKind::Time, 0),
            ME.casts(Card::DustOfMoments),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            Resolve,
            stack(0),
            THEM.counters(TIMED, CounterKind::Time, 1),
            ME.has(Zone::Exile, Card::RiftBolt, 1),
        ]),
    ];
}
