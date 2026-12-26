// Generated from the card store by `just card header`: notes go below the end marker.
//! Drizzt Do'Urden {3}{G}{W}
//! Legendary Creature — Elf Ranger, 3/3
//!
//! Double strike
//! When Drizzt enters, create Guenhwyvar, a legendary 4/1 green Cat creature token with trample.
//! Whenever a creature dies, if it had power greater than Drizzt's power, put a number of +1/+1
//! counters on Drizzt equal to the difference.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Drizzt Do'Urden
static GUENHWYVAR: CardDef = Token::Guenhwyvar.keywords(Keywords::TRAMPLE).card();

const A_CREATURE_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
);

pub static CARD: CardDef = Printed::DrizztDourden
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        when_enters(&create_tokens(you(), &GUENHWYVAR, 1)),
        Ability::triggered(&A_CREATURE_DIES)
            .only_if(&Condition::Compare(
                Amount::Power(Objects::TriggeredOn),
                Comparison::MoreThan,
                Amount::Power(Objects::This),
            ))
            .effect(&Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Difference(
                    &Amount::Power(Objects::TriggeredOn),
                    &Amount::Power(Objects::This),
                ),
            }),
    ])
    .card()
    .creating(&[&GUENHWYVAR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
