// Generated from the card store by `just card header`: notes go below the end marker.
//! Dracogenesis {6}{R}{R}
//! Enchantment
//!
//! You may cast Dragon spells without paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dracogenesis
    .abilities(&[Ability::rule_change(&RuleChange::cast_without_paying(
        Players::You,
        Filter::Subtype(Subtype::Dragon),
        None,
    ))])
    .card();
