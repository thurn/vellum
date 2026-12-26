// Generated from the card store by `just card header`: notes go below the end marker.
//! Tainted Adversary {1}{B}
//! Creature — Zombie, 2/3
//!
//! Deathtouch
//! When this creature enters, you may pay {2}{B} any number of times. When you pay this cost one or
//! more times, put that many +1/+1 counters on this creature, then create twice that many 2/2 black
//! Zombie creature tokens with decayed. (A creature with decayed can't block. When it attacks,
//! sacrifice it at end of combat.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ZOMBIE_DECAYED;

const COUNTERS: Effect = Effect::AddCounters {
    objects: Objects::This,
    kind: CounterKind::PlusOne,
    count: Amount::Carried,
};

pub static CARD: CardDef = Printed::TaintedAdversary
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        when_enters(&sequence(&[
            may_pay_any_times(you(), mana("{2}{B}")),
            reflexive_carrying(Condition::Did, 1, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&sequence(&[
            COUNTERS,
            create_tokens_arriving(
                you(),
                &ZOMBIE_DECAYED,
                Amount::Times(2, &Amount::Carried),
                Arrival::NONE,
            ),
        ])),
    ])
    .card()
    .creating(&[&ZOMBIE_DECAYED]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
