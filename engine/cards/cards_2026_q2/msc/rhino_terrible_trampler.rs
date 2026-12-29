// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhino, Terrible Trampler {4}{G}{G}
//! Legendary Creature — Human Villain, 7/6
//!
//! Trample
//! When Rhino enters, destroy target artifact or land. Distribute three +1/+1 counters among up to
//! three other target creatures. They gain trample until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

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
            Effect::AddCounters {
                objects: nth_target(1),
                kind: CounterKind::PlusOne,
                count: Amount::Divided {
                    spec: SpecIx::new(1),
                    total: DividedTotal::Fixed(3),
                },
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

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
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
        ]),
        Scenario::new("Rhino announces unequal shares before its trigger resolves")
            .battlefield(P0, &[Card::Forest; 6])
            .battlefield(P1, &[Prop::Artifact, Prop::Vanilla, Prop::Flier])
            .hand(P0, &[Card::RhinoTerribleTrampler])
            .actions(&[
                ME.casts(Card::RhinoTerribleTrampler),
                Resolve,
                ME.targets(Prop::Artifact),
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                ME.answers(DecisionKind::ChooseObject, Pick::Number { n: 2 }),
                THEM.counters(Prop::Vanilla, CounterKind::PlusOne, 0),
                THEM.counters(Prop::Flier, CounterKind::PlusOne, 0),
                Resolve,
                THEM.controls(Prop::Artifact, 0),
                THEM.counters(Prop::Vanilla, CounterKind::PlusOne, 2),
                THEM.counters(Prop::Flier, CounterKind::PlusOne, 1),
            ]),
    ];
}
