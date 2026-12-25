// Generated from the card store by `just card header`: notes go below the end marker.
//! Krosan Drover {3}{G}
//! Creature — Elf, 2/2
//!
//! Creature spells you cast with mana value 6 or greater cost {2} less to cast.
// End of the generated card header.
// Provisional (unread 1782344c03f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrosanDrover
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_least(6)]),
        SpellCost::Less(2),
    ))])
    .card();
