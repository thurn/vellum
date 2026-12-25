// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Gate {6}
//! Artifact
//!
//! Creature spells you cast cost {2} less to cast.
// End of the generated card header.
// Provisional (unread 8fa246eeb68f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanarGate
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Types(Types::CREATURE),
        SpellCost::Less(2),
    ))])
    .card();
