// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Chisel {2}
//! Artifact
//!
//! Face-down creature spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamChisel
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::FaceDown]),
        SpellCost::Less(1),
    ))])
    .card();
