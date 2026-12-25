// Generated from the card store by `just card header`: notes go below the end marker.
//! Inquisitive Glimmer {W}{U}
//! Enchantment Creature — Fox Glimmer, 2/3
//!
//! Enchantment spells you cast cost {1} less to cast.
//! Unlock costs you pay cost {1} less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InquisitiveGlimmer
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::ENCHANTMENT),
            SpellCost::Less(1),
        )),
        Ability::rule_change(&RuleChange::unlock_costs(Players::You, SpellCost::Less(1))),
    ])
    .card();
