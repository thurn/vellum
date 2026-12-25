// Generated from the card store by `just card header`: notes go below the end marker.
//! Vryn Wingmare {2}{W}
//! Creature — Pegasus, 2/1
//!
//! Flying
//! Noncreature spells cost {1} more to cast.
// End of the generated card header.
// Provisional (unread 79b7e1bc0160, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VrynWingmare
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::Not(&Filter::Types(Types::CREATURE)),
        SpellCost::More(1),
    ))])
    .card();
