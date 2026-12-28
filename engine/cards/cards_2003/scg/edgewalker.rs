// Generated from the card store by `just card header`: notes go below the end marker.
//! Edgewalker {1}{W}{B}
//! Creature — Human Cleric, 2/2
//!
//! Cleric spells you cast cost {W}{B} less to cast. This effect reduces only the amount of colored
//! mana you pay. (For example, if you cast a Cleric spell with mana cost {1}{W}, it costs {1} to
//! cast.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Edgewalker
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Subtype(Subtype::Cleric),
        SpellCost::LessColoredMana(&mana("{W}{B}")),
    ))])
    .card();
