// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphere of Resistance {2}
//! Artifact
//!
//! Spells cost {1} more to cast.
// End of the generated card header.
// Provisional (unread 7bc53f665fbe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphereOfResistance
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::Any,
        SpellCost::More(1),
    ))])
    .card();
