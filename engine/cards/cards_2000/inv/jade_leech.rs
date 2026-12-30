// Generated from the card store by `just card header`: notes go below the end marker.
//! Jade Leech {2}{G}{G}
//! Creature — Leech, 5/5
//!
//! Green spells you cast cost {G} more to cast.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JadeLeech
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Colors(Colors::GREEN),
        SpellCost::MoreColoredMana(&mana("{G}")),
    ))])
    .card();
