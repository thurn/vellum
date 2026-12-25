// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloak of Mists {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't be blocked.
// End of the generated card header.
// Provisional (unread f30c02a7002e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloakOfMists
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::AttachedTo),
            when: When::AsUsual,
        }),
    ])
    .card();
