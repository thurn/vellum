// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimension X Pizzasaur {3}{B}
//! Artifact Creature — Food Alien Mutant, 2/1
//!
//! When this creature enters, put two +1/+1 counters on target creature. When you do, destroy up to
//! one target creature with mana value less than or equal to the number of counters among
//! permanents you control.
//! {2}, {T}, Sacrifice this creature: You gain 3 life and each opponent loses 3 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DimensionXPizzasaur
    .abilities(&[
        when_enters(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            reflexive(Condition::Did, 1),
        ]))
        .target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    mana_value_at_most_amount(&Amount::AllCounters(&permanents(Filter::Whose(
                        &Players::You,
                    )))),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &sequence(&[gain_life(you(), 3), lose_life(each_opponent(), 3)]),
        ),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
