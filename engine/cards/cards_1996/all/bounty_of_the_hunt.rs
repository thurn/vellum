// Generated from the card store by `just card header`: notes go below the end marker.
//! Bounty of the Hunt {3}{G}{G}
//! Instant
//!
//! You may exile a green card from your hand rather than pay this spell's mana cost.
//! Distribute three +1/+1 counters among one, two, or three target creatures. For each +1/+1
//! counter you put on a creature this way, remove a +1/+1 counter from that creature at the
//! beginning of the next cleanup step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BountyOfTheHunt
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature().range(1, 3))
            // Each creature remembers how many counters this put on it.
            .effect(&for_each_target(
                0,
                &sequence(&[
                    distribute_counters(CounterKind::PlusOne, 3),
                    delay_carrying_with(1, Amount::ThatMany, target()),
                ]),
            )),
        Ability::triggered(&Trigger::step(TurnStep::Cleanup, Players::EachPlayer).next()).effect(
            &Effect::Counters(CounterEffect::RemoveCounters {
                objects: carried_object(),
                kind: Some(CounterKind::PlusOne),
                count: Amount::Carried,
                up_to: false,
            }),
        ),
    ])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::exile(
            1,
            Zone::Hand,
            Filter::Colors(Colors::GREEN),
        )],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Bounty of the Hunt's counters come off at the cleanup step")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Prop::Vanilla,
                    Prop::Flier,
                ],
            )
            .hand(P0, &[Card::BountyOfTheHunt])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(Card::BountyOfTheHunt),
                ME.target_count(1),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 3),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 0),
            ]),
        // Two targets: the caster divides the counters as it casts, and is asked nothing
        // about an order as it resolves.
        Scenario::new("Bounty of the Hunt divides its counters between two creatures")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Prop::Vanilla,
                    Prop::Flier,
                ],
            )
            .hand(P0, &[Card::BountyOfTheHunt])
            .actions(&[
                ME.casts(Card::BountyOfTheHunt),
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                ME.answers(DecisionKind::ChooseObject, Pick::Number { n: 1 }),
                Resolve,
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
                ME.counters(Prop::Flier, CounterKind::PlusOne, 2),
            ]),
    ];
}
