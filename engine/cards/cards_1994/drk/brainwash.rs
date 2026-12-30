// Generated from the card store by `just card header`: notes go below the end marker.
//! Brainwash {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack unless its controller pays {3}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Brainwash
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackCostOn(Objects::AttachedTo, ManaCost::generic(3)),
            when: When::AsUsual,
        }),
    ])
    .card();
