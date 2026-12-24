// Generated from the card store by `just card header`: notes go below the end marker.
//! Geist of Saint Thalia {1}{U}
//! Legendary Creature — Spirit Cleric, 1/2
//!
//! Flying
//! Noncreature spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread 0e26e1ed3ce5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeistOfSaintThalia
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Not(&Filter::Types(Types::CREATURE)),
        SpellCost::Less(1),
    ))])
    .card();
