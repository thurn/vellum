// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Monstrosity {7}{R}
//! Creature — Hellion, 5/5
//!
//! This spell costs {X} less to cast, where X is the greatest power among creatures you control.
//! Trample
// End of the generated card header.
// Provisional (unread 0b0dbdd94c4b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenMonstrosity
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::LessBy(&Amount::Greatest(
            Stat::Power,
            &permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
        )),
    ))
    .on_the_stack()
    .where_x()])
    .card();
