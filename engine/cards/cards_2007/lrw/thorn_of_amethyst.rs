// Generated from the card store by `just card header`: notes go below the end marker.
//! Thorn of Amethyst {2}
//! Artifact
//!
//! Noncreature spells cost {1} more to cast.
// End of the generated card header.
// Provisional (unread 30d766592cec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThornOfAmethyst
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::Not(&Filter::Types(Types::CREATURE)),
        SpellCost::More(1),
    ))])
    .card();
