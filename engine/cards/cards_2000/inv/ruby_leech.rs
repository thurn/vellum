// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruby Leech {1}{R}
//! Creature — Leech, 2/2
//!
//! First strike
//! Red spells you cast cost {R} more to cast.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RubyLeech
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Colors(Colors::RED),
        SpellCost::MoreColoredMana(&mana("{R}")),
    ))])
    .card();
