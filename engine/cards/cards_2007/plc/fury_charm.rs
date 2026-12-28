// Generated from the card store by `just card header`: notes go below the end marker.
//! Fury Charm {1}{R}
//! Instant
//!
//! Choose one —
//! • Destroy target artifact.
//! • Target creature gets +1/+1 and gains trample until end of turn.
//! • Remove two time counters from target permanent or suspended card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FuryCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Types(Types::ARTIFACT))],
        ),
        Mode::new(
            &modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &remove_counters(target(), CounterKind::Time, 2),
            &[TargetSpec::permanent_or_exiled(
                Filter::PERMANENT_OR_SUSPENDED,
            )],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHARM: &str = Card::FuryCharm;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("It removes the last time counter from a suspended card, which is cast")
            .interaction(&[Card::RiftBolt])
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .battlefield(P1, &[Prop::Artifact])
            .hand(P0, &[Card::RiftBolt, CHARM])
            .actions(&[
                ME.activates(Card::RiftBolt, 1),
                ME.casts(CHARM),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                ME.targets(Card::RiftBolt),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::RiftBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        Scenario::new("It removes the last time counter from a permanent with vanishing")
            .interaction(&[Card::WaningWurm])
            .battlefield(P0, &[Card::Mountain, Card::Mountain])
            .permanents(
                P1,
                &[Permanent::new(Card::WaningWurm).counters(CounterKind::Time, 1)],
            )
            .hand(P0, &[CHARM])
            .actions(&[
                ME.casts(CHARM),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                ME.targets(Card::WaningWurm),
                Resolve,
                THEM.counters(Card::WaningWurm, CounterKind::Time, 0),
                Resolve,
                THEM.has(Zone::Graveyard, Card::WaningWurm, 1),
            ]),
    ];
}
