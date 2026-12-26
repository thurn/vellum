// Generated from the card store by `just card header`: notes go below the end marker.
//! Search Party Captain {3}{W}
//! Creature — Human Soldier, 2/2
//!
//! This spell costs {1} less to cast for each creature you attacked with this turn.
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::SearchPartyCaptain
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Tally(
                Players::You,
                Tally::CreaturesAttacked,
                Span::ThisTurn,
            )),
        ))
        .on_the_stack(),
        when_enters(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
