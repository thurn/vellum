// Generated from the card store by `just card header`: notes go below the end marker.
//! Vanquish the Horde {6}{W}{W}
//! Sorcery
//!
//! This spell costs {1} less to cast for each creature on the battlefield.
//! Destroy all creatures.
// End of the generated card header.
// Provisional (unread 484eedf9c3b7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VanquishTheHorde
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&permanents(Filter::Types(Types::CREATURE)))),
        ))
        .on_the_stack(),
        Ability::spell().effect(&destroy(permanents(Filter::Types(Types::CREATURE)))),
    ])
    .card();
