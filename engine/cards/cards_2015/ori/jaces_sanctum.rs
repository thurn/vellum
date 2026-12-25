// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace's Sanctum {3}{U}
//! Enchantment
//!
//! Instant and sorcery spells you cast cost {1} less to cast.
//! Whenever you cast an instant or sorcery spell, scry 1.
// End of the generated card header.
// Provisional (unread 54783932a304, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JacesSanctum
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&scry(you(), 1)),
    ])
    .card();
