// Generated from the card store by `just card header`: notes go below the end marker.
//! Unbounded Potential {1}{W}
//! Instant
//!
//! Choose one —
//! • Put a +1/+1 counter on each of up to two target creatures.
//! • Proliferate. (Choose any number of permanents and/or players, then give each another counter
//! of each kind already there.)
//! Entwine {3}{W} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnboundedPotential
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &add_counters(target(), CounterKind::PlusOne, 1),
            &[TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            )],
        ),
        Mode::new(&Effect::Proliferate, &[]),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{3}{W}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const POTENTIAL: &str = Card::UnboundedPotential;
    const BEAR: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Entwined Unbounded Potential proliferates the counter it just put")
                .hand(P0, &[POTENTIAL])
                .battlefield(
                    P0,
                    &[
                        BEAR,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .actions(&[
                    Action::Cast {
                        player: P0,
                        card: POTENTIAL,
                        face: FaceIx::FRONT,
                        costs: Castings::only(0),
                    },
                    ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
                    Resolve,
                    ME.answers(DecisionKind::ChooseUpTo, Pick::Card { card: BEAR }),
                    ME.counters(BEAR, CounterKind::PlusOne, 2),
                ]),
        ];
}
