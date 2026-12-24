// Generated from the card store by `just card header`: notes go below the end marker.
//! Etherium Sculptor {1}{U}
//! Artifact Creature — Vedalken Artificer, 1/2
//!
//! Artifact spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread 98fac191300e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtheriumSculptor
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Types(Types::ARTIFACT),
        SpellCost::Less(1),
    ))])
    .card();
