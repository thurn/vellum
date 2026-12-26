// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Adversary {1}{U}
//! Creature — Spirit, 2/1
//!
//! Flash
//! Flying
//! When this creature enters, you may pay {1}{U} any number of times. When you pay this cost one or
//! more times, put that many +1/+1 counters on this creature, then up to that many other target
//! artifacts, creatures, and/or enchantments phase out.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COUNTERS: Effect = Effect::AddCounters {
    objects: Objects::This,
    kind: CounterKind::PlusOne,
    count: Amount::Carried,
};

pub static CARD: CardDef = Printed::SpectralAdversary
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        when_enters(&sequence(&[
            may_pay_any_times(you(), mana("{1}{U}")),
            reflexive_carrying(Condition::Did, 1, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(
                &TargetSpec::up_to_carried(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                )
                .other(),
            )
            .effect(&sequence(&[COUNTERS, phase_out(target())])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
