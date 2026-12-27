// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodshed Fever {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature attacks each combat if able.
// End of the generated card header.
// Provisional (unread ec8a80a0261d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodshedFever
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::AttachedTo),
            when: When::AsUsual,
        }),
    ])
    .card();
