// Generated from the card store by `just card header`: notes go below the end marker.
//! Bounty of the Hunt {3}{G}{G}
//! Instant
//!
//! You may exile a green card from your hand rather than pay this spell's mana cost.
//! Distribute three +1/+1 counters among one, two, or three target creatures. For each +1/+1
//! counter you put on a creature this way, remove a +1/+1 counter from that creature at the
//! beginning of the next cleanup step.
// End of the generated card header.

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
            &Effect::RemoveCounters {
                objects: carried_object(),
                kind: Some(CounterKind::PlusOne),
                count: Amount::Carried,
                up_to: false,
            },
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

    pub const SCENARIOS: &[Scenario] = &[];
}
