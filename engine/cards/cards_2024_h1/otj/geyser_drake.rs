// Generated from the card store by `just card header`: notes go below the end marker.
//! Geyser Drake {2}{U}
//! Creature — Drake, 2/3
//!
//! Flying
//! During turns other than yours, spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeyserDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::Less(1),
    ))
    .only_if(&Condition::Not(&Condition::TurnOf(Players::You)))])
    .card();
