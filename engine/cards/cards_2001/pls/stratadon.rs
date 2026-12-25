// Generated from the card store by `just card header`: notes go below the end marker.
//! Stratadon {10}
//! Artifact Creature — Beast, 5/5
//!
//! Domain — This spell costs {1} less to cast for each basic land type among lands you control.
//! Trample
// End of the generated card header.
// Provisional (unread b3f6acf8d064, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Stratadon
    .keywords(Keywords::TRAMPLE)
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
