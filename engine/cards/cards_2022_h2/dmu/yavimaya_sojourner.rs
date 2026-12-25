// Generated from the card store by `just card header`: notes go below the end marker.
//! Yavimaya Sojourner {7}{G}
//! Creature — Treefolk, 4/6
//!
//! Domain — This spell costs {1} less to cast for each basic land type among lands you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YavimayaSojourner
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::LessBy(&Amount::Distinct(
            Quality::BasicLandType,
            &permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
        )),
    ))
    .on_the_stack()
    .domain()])
    .card();
