// Generated from the card store by `just card header`: notes go below the end marker.
//! Glowrider {2}{W}
//! Creature — Human Cleric, 2/1
//!
//! Noncreature spells cost {1} more to cast.
// End of the generated card header.
// Provisional (unread d7e914b6bc59, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Glowrider
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::Not(&Filter::Types(Types::CREATURE)),
        SpellCost::More(1),
    ))])
    .card();
