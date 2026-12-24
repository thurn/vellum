// Generated from the card store by `just card header`: notes go below the end marker.
//! Bound in Silence {2}{W}
//! Kindred Enchantment — Rebel Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block.
// End of the generated card header.
// Provisional (unread c6aa339c2ef3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoundInSilence
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
