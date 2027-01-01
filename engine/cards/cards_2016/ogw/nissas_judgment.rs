// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa's Judgment {4}{G}
//! Sorcery
//!
//! Support 2. (Put a +1/+1 counter on each of up to two target creatures.)
//! Choose up to one target creature an opponent controls. Each creature you control with a +1/+1
//! counter on it deals damage equal to its power to that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each creature you control with a +1/+1 counter on it." Naming the sources again as the
/// amount makes each deal damage equal to its own power.
const COUNTED: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    with_counter(CounterKind::PlusOne),
]));

pub static CARD: CardDef = Printed::NissasJudgment
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to(2, TargetKind::Permanent, Filter::Types(Types::CREATURE)),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ),
        ])
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            Effect::Damage(DamageInstruction::DealDamageFrom {
                from: COUNTED,
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Power(COUNTED),
            }),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The counters arrive first, and each creature deals its own power: the Wurm's 7 and
        // the Bears' 3 are exactly the Ancients' toughness.
        Scenario::new(
            "Nissa's Judgment deals each countered creature's own power after supporting",
        )
        .hand(P0, &[Card::NissasJudgment])
        .battlefield(
            P0,
            &[
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::CrawWurm,
                Card::GrizzlyBears,
            ],
        )
        .battlefield(P1, &[Card::IndomitableAncients])
        .actions(&[
            ME.casts(Card::NissasJudgment),
            ME.target_count(2),
            ME.targets(Card::CrawWurm),
            ME.targets(Card::GrizzlyBears),
            ME.target_count(1),
            Resolve,
            ME.counters(Card::CrawWurm, CounterKind::PlusOne, 1),
            ME.counters(Card::GrizzlyBears, CounterKind::PlusOne, 1),
            THEM.has(Zone::Graveyard, Card::IndomitableAncients, 1),
        ]),
    ];
}
