// Generated from the card store by `just card header`: notes go below the end marker.
//! Clockspinning {U}
//! Instant
//!
//! Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Choose a counter on target permanent or suspended card. Remove that counter from that permanent
//! or card or put another of those counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Clockspinning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent_or_exiled(
            Filter::PERMANENT_OR_SUSPENDED,
        ))
        .effect(&add_or_remove_counter_kind(
            Recipients::Permanents(target()),
        ))])
    .casting(&[CastingOption::Buyback(mana("{3}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPIN: &str = Card::Clockspinning;
    const CHARGED: &str = Prop::Artifact;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("It puts another counter on a permanent with one kind")
            .battlefield(P0, &[Card::Island])
            .permanents(
                P1,
                &[Permanent::new(CHARGED).counters(CounterKind::Charge, 2)],
            )
            .hand(P0, &[SPIN])
            .actions(&[
                ME.casts(SPIN),
                ME.targets(CHARGED),
                Resolve,
                ME.answers(DecisionKind::YesNo, Pick::Yes),
                THEM.counters(CHARGED, CounterKind::Charge, 3),
                ME.has(Zone::Graveyard, SPIN, 1),
            ]),
        Scenario::new("It removes a counter from a permanent with one kind")
            .battlefield(P0, &[Card::Island])
            .permanents(
                P1,
                &[Permanent::new(CHARGED).counters(CounterKind::Charge, 2)],
            )
            .hand(P0, &[SPIN])
            .actions(&[
                ME.casts(SPIN),
                ME.targets(CHARGED),
                Resolve,
                ME.answers(DecisionKind::YesNo, Pick::No),
                THEM.counters(CHARGED, CounterKind::Charge, 1),
            ]),
        Scenario::new("With buyback it returns to hand after adding a counter")
            .battlefield(P0, &[Card::Island; 4])
            .permanents(
                P1,
                &[Permanent::new(CHARGED).counters(CounterKind::Charge, 1)],
            )
            .hand(P0, &[SPIN])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: SPIN,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.targets(CHARGED),
                Resolve,
                ME.answers(DecisionKind::YesNo, Pick::Yes),
                THEM.counters(CHARGED, CounterKind::Charge, 2),
                ME.has(Zone::Hand, SPIN, 1),
                ME.has(Zone::Graveyard, SPIN, 0),
            ]),
        Scenario::new("It removes the last time counter from a suspended card, which is cast")
            .interaction(&[Card::RiftBolt])
            .battlefield(P0, &[Card::Mountain, Card::Island])
            .hand(P0, &[Card::RiftBolt, SPIN])
            .actions(&[
                ME.activates(Card::RiftBolt, 1),
                ME.casts(SPIN),
                ME.targets(Card::RiftBolt),
                Resolve,
                ME.answers(DecisionKind::YesNo, Pick::No),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::RiftBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        Scenario::new("It removes a counter of the chosen kind when a permanent has two")
            .interaction(&[Card::StonyStrength])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Forest),
                    Permanent::new(Prop::Vanilla).counters(CounterKind::Time, 1),
                ],
            )
            .hand(P0, &[Card::StonyStrength, SPIN])
            .actions(&[
                ME.casts(Card::StonyStrength),
                Resolve,
                ME.casts(SPIN),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.chooses_counter(CounterKind::Time),
                ME.answers(DecisionKind::YesNo, Pick::No),
                ME.counters(Prop::Vanilla, CounterKind::Time, 0),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("It puts a time counter on a suspended card")
            .interaction(&[Card::RiftBolt])
            .battlefield(P0, &[Card::Mountain, Card::Island, Card::Island])
            .hand(P0, &[Card::RiftBolt, SPIN, SPIN])
            .actions(&[
                ME.activates(Card::RiftBolt, 1),
                ME.casts(SPIN),
                ME.targets(Card::RiftBolt),
                Resolve,
                ME.answers(DecisionKind::YesNo, Pick::Yes),
                ME.casts(SPIN),
                ME.targets(Card::RiftBolt),
                Resolve,
                ME.answers(DecisionKind::YesNo, Pick::No),
                stack(0),
                ME.has(Zone::Exile, Card::RiftBolt, 1),
            ]),
        Scenario::new("A permanent with no counters is still a legal target and nothing happens")
            .battlefield(P0, &[Card::Island])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[SPIN])
            .actions(&[
                ME.casts(SPIN),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.has(Zone::Graveyard, SPIN, 1),
            ]),
    ];
}
