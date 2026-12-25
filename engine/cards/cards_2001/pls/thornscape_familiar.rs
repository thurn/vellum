// Generated from the card store by `just card header`: notes go below the end marker.
//! Thornscape Familiar {1}{G}
//! Creature — Insect, 2/1
//!
//! Red spells and white spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread 9b9270e99250, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThornscapeFamiliar
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::AnyOf(&[Filter::Colors(Colors::RED), Filter::Colors(Colors::WHITE)]),
        SpellCost::Less(1),
    ))])
    .card();
