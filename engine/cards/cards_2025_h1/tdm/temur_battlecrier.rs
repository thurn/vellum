// Generated from the card store by `just card header`: notes go below the end marker.
//! Temur Battlecrier {G}{U}{R}
//! Creature — Orc Ranger, 4/3
//!
//! During your turn, spells you cast cost {1} less to cast for each creature you control with power
//! 4 or greater.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemurBattlecrier
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::LessBy(&Amount::Count(&permanents(Filter::All(&[
            creature(),
            power_at_least(4),
            yours(),
        ])))),
    ))
    .only_if(&Condition::TurnOf(Players::You))])
    .card();
