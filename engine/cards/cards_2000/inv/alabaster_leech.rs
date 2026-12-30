// Generated from the card store by `just card header`: notes go below the end marker.
//! Alabaster Leech {W}
//! Creature — Leech, 1/3
//!
//! White spells you cast cost {W} more to cast.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlabasterLeech
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Colors(Colors::WHITE),
        SpellCost::MoreColoredMana(&mana("{W}")),
    ))])
    .card();
