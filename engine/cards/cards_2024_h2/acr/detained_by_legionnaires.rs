// Generated from the card store by `just card header`: notes go below the end marker.
//! Detained by Legionnaires {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block.
// End of the generated card header.
// Provisional (unread ea8a31a65ce5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DetainedByLegionnaires
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
