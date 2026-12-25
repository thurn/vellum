// Generated from the card store by `just card header`: notes go below the end marker.
//! The Lord of the Eagles {7}{U}{U}
//! Legendary Creature — Bird Noble, 8/8
//!
//! Flash
//! This spell costs {X} less to cast, where X is the total power of creatures you control with
//! flying.
//! Flying
// End of the generated card header.
// Provisional (unread cac724961e45, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheLordOfTheEagles
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::LessBy(&Amount::Power(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Keywords(Keywords::FLYING),
        ])))),
    ))
    .on_the_stack()
    .where_x()])
    .card();
