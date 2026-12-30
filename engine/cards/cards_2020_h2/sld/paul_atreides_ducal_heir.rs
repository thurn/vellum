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
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PaulAtreidesDucalHeir
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::TRAINING,
        Ability::activated(Cost::TAP)
            .only_if(&Condition::Compare(
                Amount::Power(Objects::This),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("At 4 power Paul gives the other creatures a counter and not himself")
                .permanents(
                    P0,
                    &[Permanent::new(Card::PaulAtreidesDucalHeir)
                        .counters(CounterKind::PlusOne, 3)],
                )
                .battlefield(P0, &[Prop::GreenCreature])
                .actions(&[
                    ME.activates(Card::PaulAtreidesDucalHeir, 1),
                    Resolve,
                    ME.pt(Card::PaulAtreidesDucalHeir, 4, 5),
                    ME.pt(Prop::GreenCreature, 3, 3),
                ]),
        ];
}
