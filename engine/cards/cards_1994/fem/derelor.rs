// Generated from the card store by `just card header`: notes go below the end marker.
//! Derelor {3}{B}
//! Creature — Thrull, 4/4
//!
//! Black spells you cast cost {B} more to cast.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Derelor
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Colors(Colors::BLACK),
        SpellCost::MoreColoredMana(&mana("{B}")),
    ))])
    .card();
