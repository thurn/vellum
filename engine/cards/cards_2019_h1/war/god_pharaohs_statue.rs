// Generated from the card store by `just card header`: notes go below the end marker.
//! God-Pharaoh's Statue {6}
//! Legendary Artifact
//!
//! Spells your opponents cast cost {2} more to cast.
//! At the beginning of your end step, each opponent loses 1 life.
// End of the generated card header.
// Provisional (unread a56a55fa186a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GodPharaohsStatue
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            Filter::Any,
            SpellCost::More(2),
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&lose_life(each_opponent(), 1)),
    ])
    .card();
