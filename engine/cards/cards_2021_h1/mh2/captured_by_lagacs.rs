// Generated from the card store by `just card header`: notes go below the end marker.
//! Captured by Lagacs {1}{G}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block.
//! When this Aura enters, support 2. (Put a +1/+1 counter on each of up to two target creatures.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CapturedByLagacs
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to(2, TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .other(),
            )
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AURA: &str = Card::CapturedByLagacs;

    const fn support(name: &'static str) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[AURA])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                    Prop::Vanilla,
                    Prop::GreenCreature,
                ],
            )
            .battlefield(P1, &[Prop::Flier])
    }

    pub const SCENARIOS: &[Scenario] = &[
        support("Support can leave both creatures unchanged").actions(&[
            ME.casts(AURA),
            ME.targets(Prop::Flier),
            Resolve,
            ME.target_count(0),
            Resolve,
            ME.counters(Prop::Vanilla, CounterKind::PlusOne, 0),
            THEM.counters(Prop::Flier, CounterKind::PlusOne, 0),
        ]),
        support("Support can include the enchanted creature and one of yours").actions(&[
            ME.casts(AURA),
            ME.targets(Prop::Flier),
            Resolve,
            ME.target_count(2),
            ME.targets(Prop::Vanilla),
            ME.targets(Prop::Flier),
            Resolve,
            ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
            THEM.counters(Prop::Flier, CounterKind::PlusOne, 1),
        ]),
    ];
}
