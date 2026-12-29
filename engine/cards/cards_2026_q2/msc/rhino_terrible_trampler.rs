// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhino, Terrible Trampler {4}{G}{G}
//! Legendary Creature — Human Villain, 7/6
//!
//! Trample
//! When Rhino enters, destroy target artifact or land. Distribute three +1/+1 counters among up to
//! three other target creatures. They gain trample until end of turn.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhinoTerribleTrampler
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .targeting(&[
            TargetSpec::permanent(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::LAND),
            ])),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::OneOf(&this())),
                ]),
            )
            .range(0, 3),
        ])
        .effect(&sequence(&[
            destroy(target()),
            Effect::DistributeCounters {
                objects: nth_target(1),
                kind: CounterKind::PlusOne,
                count: 3,
            },
            modify(
                nth_target(1),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Rhino destroys an artifact and puts three +1/+1 counters on another creature",
    )
    .battlefield(
        P0,
        &[
            Prop::Vanilla,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
        ],
    )
    .battlefield(P1, &[Prop::Artifact])
    .hand(P0, &[Card::RhinoTerribleTrampler])
    .actions(&[
        ME.casts(Card::RhinoTerribleTrampler),
        Resolve,
        ME.targets(Prop::Artifact),
        ME.target_count(1),
        Resolve,
        THEM.controls(Prop::Artifact, 0),
        ME.counters(Prop::Vanilla, CounterKind::PlusOne, 3),
    ])];
}
