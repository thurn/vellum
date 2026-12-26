// Generated from the card store by `just card header`: notes go below the end marker.
//! Naiad of Hidden Coves {2}{U}
//! Enchantment Creature — Nymph, 2/3
//!
//! During turns other than yours, spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaiadOfHiddenCoves
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::Less(1),
    ))
    .only_if(&Condition::Not(&Condition::TurnOf(Players::You)))])
    .card();
