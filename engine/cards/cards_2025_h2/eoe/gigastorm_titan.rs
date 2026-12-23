// Generated from the card store by `just card header`: notes go below the end marker.
//! Gigastorm Titan {4}{U}
//! Creature — Elemental, 4/4
//!
//! This spell costs {3} less to cast if you've cast another spell this turn.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You've cast another spell this turn": this one isn't counted yet when its cost is set.
const ANOTHER_SPELL: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::GigastormTitan
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::Less(3),
    ))
    .on_the_stack()
    .only_if(&ANOTHER_SPELL)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
