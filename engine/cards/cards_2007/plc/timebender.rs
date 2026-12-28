// Generated from the card store by `just card header`: notes go below the end marker.
//! Timebender {U}
//! Creature — Human Wizard, 1/1
//!
//! Morph {U}
//! When this creature is turned face up, choose one —
//! • Remove two time counters from target permanent or suspended card.
//! • Put two time counters on target permanent with a time counter on it or suspended card.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Permanent with a time counter on it or suspended card".
const TIMED: Filter = Filter::AnyOf(&[
    Filter::All(&[
        Filter::InZone(Zone::Battlefield),
        with_counter(CounterKind::Time),
    ]),
    Filter::Suspended,
]);

pub static CARD: CardDef = Printed::Timebender
    .abilities(&[
        Ability::triggered(&Trigger::TURNED_FACE_UP).choosing(&Modal::choose_one(&[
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
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{U}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BENDER: &str = Card::Timebender;
    const TURN_UP: Action = Action::TurnFaceUp {
        player: P0,
        card: BENDER,
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Turned face up, it takes the last counter from a suspended card")
            .interaction(&[Card::RiftBolt])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::RiftBolt, BENDER])
            .actions(&[
                ME.activates(Card::RiftBolt, 1),
                ME.casts_face(BENDER, FaceIx::DOWN),
                Resolve,
                TURN_UP,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.targets(Card::RiftBolt),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::RiftBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        Scenario::new("Turned face up, it puts two time counters on a timed permanent")
            .battlefield(
                P0,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .permanents(
                P1,
                &[
                    Permanent::new(Prop::Artifact).counters(CounterKind::Time, 1),
                    Permanent::new(Prop::Vanilla).counters(CounterKind::Time, 1),
                ],
            )
            .hand(P0, &[BENDER])
            .actions(&[
                ME.casts_face(BENDER, FaceIx::DOWN),
                Resolve,
                TURN_UP,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.targets(Prop::Artifact),
                Resolve,
                THEM.counters(Prop::Artifact, CounterKind::Time, 3),
                THEM.counters(Prop::Vanilla, CounterKind::Time, 1),
            ]),
    ];
}
