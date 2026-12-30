// Generated from the card store by `just card header`: notes go below the end marker.
//! Sproutback Trudge {7}{G}{G}
//! Creature — Fungus Beast, 9/7
//!
//! This spell costs {X} less to cast, where X is the amount of life you gained this turn.
//! Trample
//! At the beginning of your end step, if you gained life this turn, you may cast this creature from
//! your graveyard.
// End of the generated card header.

use crate::prelude::*;

const GAINED_LIFE: Condition = Condition::GainedLifeThisTurn(Players::You);

pub static CARD: CardDef = Printed::SproutbackTrudge
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Tally(
                Players::You,
                Tally::LifeGained,
                Span::ThisTurn,
            )),
        ))
        .on_the_stack()
        .where_x(),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&GAINED_LIFE)
            .in_graveyard()
            .effect(&may_cast_on(you(), this(), &CastTerms::PLAIN)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
