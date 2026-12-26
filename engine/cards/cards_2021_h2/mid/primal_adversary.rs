// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Adversary {2}{G}
//! Creature — Wolf, 4/3
//!
//! Trample
//! When this creature enters, you may pay {1}{G} any number of times. When you pay this cost one or
//! more times, put that many +1/+1 counters on this creature, then up to that many target lands you
//! control become 3/3 Wolf creatures with haste that are still lands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COUNTERS: Effect = Effect::AddCounters {
    objects: Objects::This,
    kind: CounterKind::PlusOne,
    count: Amount::Carried,
};

pub static CARD: CardDef = Printed::PrimalAdversary
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&sequence(&[
            may_pay_any_times(you(), mana("{1}{G}")),
            reflexive_carrying(Condition::Did, 1, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_carried(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), yours()]),
            ))
            .effect(&sequence(&[
                COUNTERS,
                modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Wolf),
                        Modification::AddKeywords(Keywords::HASTE),
                    ],
                    Duration::Indefinite,
                ),
                modify(
                    target(),
                    &[Modification::AddTypes(Types::LAND)],
                    Duration::Indefinite,
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
