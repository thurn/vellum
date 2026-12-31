// Generated from the card store by `just card header`: notes go below the end marker.
//! Ebon Praetor {4}{B}{B}
//! Creature — Avatar Praetor, 5/5
//!
//! First strike, trample
//! At the beginning of your upkeep, put a -2/-2 counter on this creature.
//! Sacrifice a creature: Remove a -2/-2 counter from this creature. If the sacrificed creature was
//! a Thrull, put a +1/+0 counter on this creature. Activate only during your upkeep and only once
//! each turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::EbonPraetor
        .keywords(Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE))
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::MinusTwoMinusTwo, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::sacrifice(creature())]))
                .effect(&sequence(&[
                    remove_counters(this(), CounterKind::MinusTwoMinusTwo, 1),
                    if_then(
                        Condition::Is(
                            Objects::Paid(CostAction::Sacrifice),
                            Filter::Subtype(Subtype::Thrull),
                        ),
                        &add_counters(this(), CounterKind::PlusOnePlusZero, 1),
                    ),
                ]))
                .during_your_upkeep()
                .once_each_turn(),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
