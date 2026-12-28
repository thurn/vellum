// Generated from the card store by `just card header`: notes go below the end marker.
//! Witch-Maw Nephilim {G}{W}{U}{B}
//! Creature — Nephilim, 1/1
//!
//! Whenever you cast a spell, you may put two +1/+1 counters on this creature.
//! Whenever this creature attacks, it gains trample until end of turn if its power is 10 or
//! greater.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitchMawNephilim
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 2))),
        Ability::triggered(&Trigger::ATTACKS).effect(&if_then(
            Condition::Compare(
                Amount::Power(Objects::This),
                Comparison::AtLeast,
                Amount::Fixed(10),
            ),
            &modify(
                this(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
