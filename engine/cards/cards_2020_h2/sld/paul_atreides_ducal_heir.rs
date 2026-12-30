// Generated from the card store by `just card header`: notes go below the end marker.
//! Paul Atreides, Ducal Heir {1}{W}
//! Legendary Creature — Human Noble, 1/2
//!
//! Vigilance
//! Training (Whenever this creature attacks with another creature with greater power, put a +1/+1
//! counter on this creature.)
//! {T}: Put a +1/+1 counter on each other creature you control. Activate only if Paul Atreides's
//! power is 4 or greater.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PaulAtreidesDucalHeir
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::TRAINING,
        Ability::activated(Cost::TAP)
            .only_if(&Condition::Is(this(), power_at_least(4)))
            .effect(&add_counters(
                Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                CounterKind::PlusOne,
                1,
            )),
    ])
    .card();
