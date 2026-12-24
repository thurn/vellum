// Generated from the card store by `just card header`: notes go below the end marker.
//! Feroz's Ban {6}
//! Artifact
//!
//! Creature spells cost {2} more to cast.
// End of the generated card header.
// Provisional (unread fa7c6058415d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FerozsBan
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::Types(Types::CREATURE),
        SpellCost::More(2),
    ))])
    .card();
