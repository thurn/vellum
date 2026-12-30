// Generated from the card store by `just card header`: notes go below the end marker.
//! Sapphire Leech {1}{U}
//! Creature — Leech, 2/2
//!
//! Flying
//! Blue spells you cast cost {U} more to cast.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SapphireLeech
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Colors(Colors::BLUE),
        SpellCost::MoreColoredMana(&mana("{U}")),
    ))])
    .card();
