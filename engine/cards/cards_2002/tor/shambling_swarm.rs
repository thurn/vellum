// Generated from the card store by `just card header`: notes go below the end marker.
//! Shambling Swarm {1}{B}{B}{B}
//! Creature — Horror, 3/3
//!
//! When this creature dies, distribute three -1/-1 counters among one, two, or three target
//! creatures. For each -1/-1 counter you put on a creature this way, remove a -1/-1 counter from
//! that creature at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// For each creature that got counters, as many of them come off it again.
const TAKE_THEM_OFF: Ability = Ability::triggered(
    &Trigger::step(TurnStep::End, Players::EachPlayer).next(),
)
.effect(&Effect::Counters(CounterEffect::RemoveCounters {
    objects: carried_object(),
    kind: Some(CounterKind::MinusOne),
    count: Amount::Carried,
    up_to: false,
}));

pub static CARD: CardDef = Printed::ShamblingSwarm
    .abilities(&[
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::creature().range(1, 3))
            .effect(&sequence(&[
                distribute_counters(CounterKind::MinusOne, 3),
                Effect::Keyword(&KeywordEffect::DelayForCountersPut(1)),
            ])),
        TAKE_THEM_OFF,
    ])
    .card();
