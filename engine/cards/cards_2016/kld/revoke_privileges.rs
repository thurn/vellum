// Generated from the card store by `just card header`: notes go below the end marker.
//! Revoke Privileges {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack, block, or crew Vehicles.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RevokePrivileges
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Crew(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
