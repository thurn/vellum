// Generated from the card store by `just card header`: notes go below the end marker.
//! Starnheim Aspirant {2}{W}
//! Creature — Human Cleric, 2/2
//!
//! Angel spells you cast cost {2} less to cast.
// End of the generated card header.
// Provisional (unread 385065aa60f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarnheimAspirant
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Subtype(Subtype::Angel),
        SpellCost::Less(2),
    ))])
    .card();
