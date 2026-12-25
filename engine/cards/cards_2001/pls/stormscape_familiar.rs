// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormscape Familiar {1}{U}
//! Creature — Bird, 1/1
//!
//! Flying
//! White spells and black spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread 33f07679586c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormscapeFamiliar
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::AnyOf(&[Filter::Colors(Colors::WHITE), Filter::Colors(Colors::BLACK)]),
        SpellCost::Less(1),
    ))])
    .card();
