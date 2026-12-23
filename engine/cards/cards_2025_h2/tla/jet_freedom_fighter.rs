// Generated from the card store by `just card header`: notes go below the end marker.
//! Jet, Freedom Fighter {2}{R/W}{R/W}{R/W}
//! Legendary Creature — Human Rebel Ally, 3/1
//!
//! When Jet enters, he deals damage equal to the number of creatures you control to target creature
//! an opponent controls.
//! When Jet dies, put a +1/+1 counter on each of up to two target creatures.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JetFreedomFighter
    .abilities(&[
        when_enters(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Count(&permanents(Filter::All(&[creature(), yours()]))),
        })
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ]))),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature()))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
