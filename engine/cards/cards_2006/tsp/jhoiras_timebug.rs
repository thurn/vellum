// Generated from the card store by `just card header`: notes go below the end marker.
//! Jhoira's Timebug {2}
//! Artifact Creature — Insect, 1/2
//!
//! {T}: Choose target permanent you control or suspended card you own. If that permanent or card
//! has a time counter on it, you may remove a time counter from it or put another time counter on
//! it.
// End of the generated card header.

use crate::prelude::*;

/// "Permanent you control or suspended card you own".
const YOURS: Filter = Filter::AnyOf(&[
    Filter::All(&[
        Filter::InZone(Zone::Battlefield),
        Filter::Whose(&Players::You),
    ]),
    Filter::All(&[Filter::Suspended, Filter::Whose(&Players::You)]),
]);

/// "If that permanent or card has a time counter on it".
const TIMED: Condition = Condition::Compare(
    Amount::Counters(target(), CounterKind::Time),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

/// "You may remove a time counter from it or put another time counter on it".
const ADJUST: Effect = may(
    you(),
    &one_of(&[
        remove_counters(target(), CounterKind::Time, 1),
        add_counters(target(), CounterKind::Time, 1),
    ]),
);

pub static CARD: CardDef = Printed::JhoirasTimebug
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::permanent_or_exiled(YOURS))
        .effect(&if_then(TIMED, &ADJUST))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BUG: &str = Card::JhoirasTimebug;
    const TIMER: &str = Prop::Artifact;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("It removes a time counter from a permanent you control")
            .battlefield(P0, &[BUG])
            .permanents(
                P0,
                &[Permanent::new(TIMER).counters(CounterKind::Time, 2)],
            )
            .actions(&[
                ME.activates(BUG, 0),
                ME.targets(TIMER),
                Resolve,
                ME.answers(DecisionKind::YesNo, Pick::Yes),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.counters(TIMER, CounterKind::Time, 1),
            ]),
        Scenario::new("It puts another time counter on a suspended card you own")
            .interaction(&[Card::RiftBolt])
            .battlefield(P0, &[BUG, Card::Mountain])
            .hand(P0, &[Card::RiftBolt])
            .actions(&[
                ME.activates(Card::RiftBolt, 1),
                ME.activates(BUG, 0),
                ME.targets(Card::RiftBolt),
                Resolve,
                ME.answers(DecisionKind::YesNo, Pick::Yes),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                stack(0),
                ME.has(Zone::Exile, Card::RiftBolt, 1),
            ]),
        Scenario::new("You may leave the time counters as they are")
            .battlefield(P0, &[BUG])
            .permanents(
                P0,
                &[Permanent::new(TIMER).counters(CounterKind::Time, 2)],
            )
            .actions(&[
                ME.activates(BUG, 0),
                ME.targets(TIMER),
                Resolve,
                ME.answers(DecisionKind::YesNo, Pick::No),
                ME.counters(TIMER, CounterKind::Time, 2),
            ]),
        Scenario::new("Nothing happens to a permanent with no time counter")
            .battlefield(P0, &[BUG])
            .permanents(P0, &[Permanent::new(TIMER)])
            .actions(&[
                ME.activates(BUG, 0),
                ME.targets(TIMER),
                Resolve,
                ME.counters(TIMER, CounterKind::Time, 0),
            ]),
    ];
}
