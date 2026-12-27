// Generated from the card store by `just card header`: notes go below the end marker.
//! Ragemonger {1}{B}{R}
//! Creature — Minotaur Shaman, 2/3
//!
//! Minotaur spells you cast cost {B}{R} less to cast. This effect reduces only the amount of
//! colored mana you pay. (For example, if you cast a Minotaur spell with mana cost {2}{R}, it costs
//! {2} to cast.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ragemonger
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Subtype(Subtype::Minotaur),
        SpellCost::LessColoredMana(&mana("{B}{R}")),
    ))])
    .card();
