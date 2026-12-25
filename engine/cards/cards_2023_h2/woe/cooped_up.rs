// Generated from the card store by `just card header`: notes go below the end marker.
//! Cooped Up {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block.
//! {2}{W}: Exile enchanted creature.
// End of the generated card header.
// Provisional (unread 4c9344964cf1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoopedUp
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&exile(Objects::AttachedTo)),
    ])
    .card();
